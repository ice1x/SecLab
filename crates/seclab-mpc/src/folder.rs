//! The plugin folder: where the patch and the identity come from (000269).
//!
//! An MPC plugin is a folder `<Manufacturer> - VST - <Name>/` in `VST2 Plugins` on a drive:
//!
//! ```text
//! <Manufacturer> - VST - <Name>/
//! ├── plugin.json          name, manufacturer, uid, kind, binaries
//! ├── VST/<slug>-arm32.so  ← this library (32-bit MPCs)
//! ├── VST/<slug>-arm64.so  ← this library (64-bit MPCs)
//! └── Content/patch.vbp    the SecLab patch (RON), as in the CLAP export
//! ```
//!
//! The VST2 host gives a plugin no path to its own folder, so the library asks the OS where
//! its code was loaded from (`/proc/self/maps` on the MPC's Linux, `dladdr` on macOS for the
//! desktop host simulator) and walks up to the folder holding `plugin.json` — the approach of
//! the SDK's `mpc_resources.h`. `MPC_PLUGIN_FOLDER` overrides it for tests.
//!
//! The MPC finds a plugin's skins and saved projects by the name, manufacturer and uid the
//! binary reports, so those come from `plugin.json` verbatim. Nothing here may take the MPC
//! down: a missing or broken manifest or patch falls back to the built-in identity / patch and
//! the problem is reported to stderr.

use std::path::{Path, PathBuf};

use seclab_nodes::Registry;
use seclab_project::ProjectDoc;

use crate::synth::{self, Info};

/// The manifest file at the root of the plugin folder.
pub const MANIFEST: &str = "plugin.json";

/// The patch, relative to the plugin folder (same file name as the CLAP export's resource).
pub const PATCH: &str = "Content/patch.vbp";

/// Environment variable that points the library at a plugin folder (tests, host simulator).
pub const FOLDER_ENV: &str = "MPC_PLUGIN_FOLDER";

/// What `plugin.json` says about the plugin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub name: String,
    pub manufacturer: String,
    pub uid: i32,
    /// `"1.0.0"`-style version, if given.
    pub version: Option<String>,
    /// `"effect"` (else an instrument).
    pub is_effect: bool,
}

impl Manifest {
    /// Parses `plugin.json`.
    ///
    /// # Errors
    ///
    /// A message naming the first missing or malformed field.
    pub fn parse(json: &str) -> Result<Self, String> {
        let v: serde_json::Value =
            serde_json::from_str(json).map_err(|e| format!("{MANIFEST} is not valid JSON: {e}"))?;
        let text = |key: &str| -> Result<String, String> {
            match v.get(key).and_then(serde_json::Value::as_str) {
                Some(s) if !s.trim().is_empty() => Ok(s.to_owned()),
                _ => Err(format!("{MANIFEST}: `{key}` must be a non-empty string")),
            }
        };
        let uid = v
            .get("uid")
            .ok_or_else(|| format!("{MANIFEST}: `uid` is missing"))
            .and_then(parse_uid)?;
        let kind = v
            .get("kind")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("instrument");
        let is_effect = match v.get("isInstrument").and_then(serde_json::Value::as_bool) {
            Some(instrument) => !instrument,
            None => kind.eq_ignore_ascii_case("effect"),
        };
        Ok(Self {
            name: text("name")?,
            manufacturer: text("manufacturer")?,
            uid,
            version: v
                .get("version")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
            is_effect,
        })
    }
}

/// A `uid` as the MPC accepts it: a four-character code (`"AcWb"`), a `"0x…"` hex string, a
/// decimal string, or an integer.
fn parse_uid(value: &serde_json::Value) -> Result<i32, String> {
    let bad = || format!("{MANIFEST}: `uid` must be a four-character code such as \"AcWb\"");
    let as_i32 = |n: u64| u32::try_from(n).map(|u| u as i32).map_err(|_| bad());
    match value {
        serde_json::Value::Number(n) => n.as_u64().ok_or_else(bad).and_then(as_i32),
        serde_json::Value::String(s) => {
            if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
                u32::from_str_radix(hex, 16)
                    .map(|u| u as i32)
                    .map_err(|_| bad())
            } else if let Ok(code) = <[u8; 4]>::try_from(s.as_bytes()) {
                if code.iter().all(|b| (0x20..0x7F).contains(b)) {
                    Ok(crate::abi::fourcc(&code))
                } else {
                    Err(bad())
                }
            } else {
                s.parse::<u64>().map_err(|_| bad()).and_then(as_i32)
            }
        }
        _ => Err(bad()),
    }
}

/// The nearest folder at or above `library`'s directory that holds `plugin.json`.
#[must_use]
pub fn find_plugin_folder(library: &Path) -> Option<PathBuf> {
    library
        .parent()?
        .ancestors()
        .find(|dir| dir.join(MANIFEST).is_file())
        .map(Path::to_path_buf)
}

/// The path of the shared object containing `addr`, from the text of `/proc/self/maps`.
#[must_use]
pub fn library_in_maps(maps: &str, addr: usize) -> Option<PathBuf> {
    maps.lines().find_map(|line| {
        let mut fields = line.splitn(6, char::is_whitespace);
        let range = fields.next()?;
        let (lo, hi) = range.split_once('-')?;
        let (lo, hi) = (
            usize::from_str_radix(lo, 16).ok()?,
            usize::from_str_radix(hi, 16).ok()?,
        );
        if addr < lo || addr >= hi {
            return None;
        }
        // perms, offset, dev, inode, then the path (which may contain spaces).
        for _ in 0..4 {
            fields.next()?;
        }
        let path = fields.next()?.trim_start();
        let path = path.strip_suffix(" (deleted)").unwrap_or(path);
        path.starts_with('/').then(|| PathBuf::from(path))
    })
}

/// A function whose address lies inside this library.
fn anchor() {}

/// Where the OS loaded this library's code from, if it can say.
#[must_use]
pub fn library_path() -> Option<PathBuf> {
    let addr = anchor as *const () as usize;
    #[cfg(target_os = "linux")]
    {
        let maps = std::fs::read_to_string("/proc/self/maps").ok()?;
        library_in_maps(&maps, addr)
    }
    #[cfg(target_os = "macos")]
    {
        let mut info = std::mem::MaybeUninit::<libc::Dl_info>::zeroed();
        // SAFETY: dladdr only reads `addr` and fills `info`.
        if unsafe { libc::dladdr(addr as *const libc::c_void, info.as_mut_ptr()) } == 0 {
            return None;
        }
        // SAFETY: filled by a successful dladdr.
        let info = unsafe { info.assume_init() };
        if info.dli_fname.is_null() {
            return None;
        }
        // SAFETY: dladdr returns a NUL-terminated path owned by the loader.
        let name = unsafe { std::ffi::CStr::from_ptr(info.dli_fname) };
        let path = PathBuf::from(name.to_str().ok()?);
        std::path::absolute(path).ok()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = addr;
        None
    }
}

/// The plugin folder this library belongs to: `MPC_PLUGIN_FOLDER` if set, otherwise the
/// nearest folder above the library holding `plugin.json`.
#[must_use]
pub fn locate() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(FOLDER_ENV) {
        let dir = PathBuf::from(dir);
        return dir.is_dir().then_some(dir);
    }
    find_plugin_folder(&library_path()?)
}

/// The patch and identity to run, plus anything that went wrong reading them.
pub struct Loaded {
    pub doc: ProjectDoc,
    pub info: Info,
    pub problems: Vec<String>,
}

/// Reads the identity and patch from `folder`, falling back to `default_info` / the built-in
/// patch for whatever is missing or broken.
#[must_use]
pub fn load(folder: Option<&Path>, registry: &Registry, default_info: Info) -> Loaded {
    let mut problems = Vec::new();
    let mut info = default_info;
    let mut doc = None;
    if let Some(dir) = folder {
        match std::fs::read_to_string(dir.join(MANIFEST))
            .map_err(|e| format!("cannot read {MANIFEST}: {e}"))
            .and_then(|json| Manifest::parse(&json))
        {
            Ok(m) => {
                info.name = m.name;
                info.vendor = m.manufacturer;
                info.unique_id = m.uid;
                if let Some(version) = m.version {
                    info.version = synth::vst_version(&version);
                }
                info.is_effect = m.is_effect;
            }
            Err(e) => problems.push(e),
        }
        match std::fs::read_to_string(dir.join(PATCH)) {
            Ok(ron) => match seclab_project::open_ron(&ron) {
                Ok(d) => doc = Some(d),
                Err(e) => problems.push(format!("{PATCH} is not a valid patch: {e}")),
            },
            Err(e) => problems.push(format!("cannot read {PATCH}: {e}")),
        }
    }
    let doc = doc.unwrap_or_else(|| seclab_engine::default_patch(registry));
    // The binary's truth: a patch with `audio-in` is an effect whatever the manifest says.
    let patch_is_effect = synth::is_effect(&doc);
    if folder.is_some() && info.is_effect != patch_is_effect {
        problems.push(format!(
            "{MANIFEST} says {} but the patch is {}; using the patch",
            kind_name(info.is_effect),
            kind_name(patch_is_effect)
        ));
    }
    info.is_effect = patch_is_effect;
    Loaded {
        doc,
        info,
        problems,
    }
}

fn kind_name(is_effect: bool) -> &'static str {
    if is_effect {
        "an effect"
    } else {
        "an instrument"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unique, self-removing temp folder.
    struct Temp(PathBuf);
    impl Temp {
        fn new(tag: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "seclab-mpc-{tag}-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const SDK_EXAMPLE: &str = r#"{
      "name": "Wobble", "manufacturer": "Acme", "version": "1.0.0", "format": "vst2",
      "kind": "instrument", "uid": "AcWb", "category": "Synth", "numInputs": 0, "numOutputs": 2,
      "file32": "VST/wobble-arm32.so", "file64": "VST/wobble-arm64.so",
      "description": "A wobbly bass synth with a tempo-synced LFO."
    }"#;

    fn info() -> Info {
        crate::default_info()
    }

    #[test]
    fn the_sdk_example_manifest_parses() {
        let m = Manifest::parse(SDK_EXAMPLE).unwrap();
        assert_eq!(m.name, "Wobble");
        assert_eq!(m.manufacturer, "Acme");
        assert_eq!(m.uid, crate::abi::fourcc(b"AcWb"));
        assert_eq!(m.version.as_deref(), Some("1.0.0"));
        assert!(!m.is_effect);
    }

    #[test]
    fn every_uid_form_the_mpc_accepts_parses() {
        let uid =
            |v: &str| Manifest::parse(&format!(r#"{{"name":"a","manufacturer":"b","uid":{v}}}"#));
        let ac_wb = crate::abi::fourcc(b"AcWb");
        assert_eq!(uid(r#""AcWb""#).unwrap().uid, ac_wb);
        assert_eq!(uid(r#""0x41635762""#).unwrap().uid, ac_wb);
        assert_eq!(uid(r#""1097029474""#).unwrap().uid, ac_wb);
        assert_eq!(uid("1097029474").unwrap().uid, ac_wb);
        assert_eq!(
            uid("4294967295").unwrap().uid,
            -1,
            "full u32 range wraps like the C cast"
        );
        for bad in [
            r#""Ac""#,
            r#""AcWbX1""#,
            r#""0xZZ""#,
            "-1",
            "4294967296",
            "true",
            r#""Acéb""#,
        ] {
            assert!(uid(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn kind_and_is_instrument_decide_the_type() {
        let parse = |extra: &str| {
            Manifest::parse(&format!(
                r#"{{"name":"a","manufacturer":"b","uid":"AcWb"{extra}}}"#
            ))
            .unwrap()
            .is_effect
        };
        assert!(!parse(""), "default is an instrument");
        assert!(parse(r#","kind":"Effect""#), "case-insensitive");
        assert!(
            !parse(r#","kind":"effect","isInstrument":true"#),
            "isInstrument wins"
        );
    }

    #[test]
    fn a_manifest_without_name_manufacturer_or_uid_is_refused() {
        for json in [
            r#"{"manufacturer":"b","uid":"AcWb"}"#,
            r#"{"name":"  ","manufacturer":"b","uid":"AcWb"}"#,
            r#"{"name":"a","uid":"AcWb"}"#,
            r#"{"name":"a","manufacturer":"b"}"#,
            "not json",
        ] {
            assert!(Manifest::parse(json).is_err(), "{json}");
        }
    }

    #[test]
    fn the_folder_is_found_above_the_library() {
        let t = Temp::new("find");
        let plugin = t.0.join("Acme - VST - Wobble");
        std::fs::create_dir_all(plugin.join("VST")).unwrap();
        std::fs::write(plugin.join(MANIFEST), SDK_EXAMPLE).unwrap();
        let lib = plugin.join("VST/wobble-arm64.so");
        assert_eq!(find_plugin_folder(&lib), Some(plugin.clone()));
        assert_eq!(find_plugin_folder(&plugin.join("lib.so")), Some(plugin));
        assert_eq!(find_plugin_folder(&t.0.join("elsewhere/lib.so")), None);
    }

    #[test]
    fn the_library_is_found_in_proc_self_maps() {
        let maps = "\
55d0c0000000-55d0c0010000 r--p 00000000 08:01 123 /usr/bin/MPC
7f0000000000-7f0000100000 r-xp 00000000 08:01 456 /media/usb/VST2 Plugins/Acme - VST - Wobble/VST/wobble-arm64.so
7f0000100000-7f0000200000 rw-p 00000000 00:00 0
7f0000200000-7f0000300000 r-xp 00000000 08:01 789 /tmp/old.so (deleted)
";
        assert_eq!(
            library_in_maps(maps, 0x7f00_0000_8000),
            Some(PathBuf::from(
                "/media/usb/VST2 Plugins/Acme - VST - Wobble/VST/wobble-arm64.so"
            )),
            "paths with spaces survive"
        );
        assert_eq!(
            library_in_maps(maps, 0x7f00_0010_0001),
            None,
            "anonymous mapping"
        );
        assert_eq!(
            library_in_maps(maps, 0x7f00_0020_0001),
            Some(PathBuf::from("/tmp/old.so"))
        );
        assert_eq!(library_in_maps(maps, 0x10), None);
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn the_running_code_knows_its_own_file() {
        let path = library_path().expect("the OS names the loaded image");
        assert!(path.is_absolute() && path.is_file(), "{}", path.display());
    }

    fn write_folder(dir: &Path, manifest: &str, patch: Option<&str>) {
        std::fs::create_dir_all(dir.join("Content")).unwrap();
        std::fs::write(dir.join(MANIFEST), manifest).unwrap();
        if let Some(p) = patch {
            std::fs::write(dir.join(PATCH), p).unwrap();
        }
    }

    fn example_patch() -> (ProjectDoc, String) {
        let ron = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/first_synth.ron"),
        )
        .unwrap();
        (seclab_project::open_ron(&ron).unwrap(), ron)
    }

    #[test]
    fn a_folder_supplies_the_identity_and_the_patch() {
        let t = Temp::new("load");
        let (doc, ron) = example_patch();
        write_folder(&t.0, SDK_EXAMPLE, Some(&ron));
        let loaded = load(Some(&t.0), &Registry::with_builtins(), info());
        assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
        assert_eq!(loaded.doc, doc);
        assert_eq!(loaded.info.name, "Wobble");
        assert_eq!(loaded.info.vendor, "Acme");
        assert_eq!(loaded.info.unique_id, crate::abi::fourcc(b"AcWb"));
        assert_eq!(loaded.info.version, 1000);
        assert!(!loaded.info.is_effect);
    }

    #[test]
    fn a_broken_patch_falls_back_to_the_built_in_one_but_keeps_the_identity() {
        let t = Temp::new("broken");
        write_folder(&t.0, SDK_EXAMPLE, Some("this is not ron"));
        let registry = Registry::with_builtins();
        let loaded = load(Some(&t.0), &registry, info());
        assert_eq!(loaded.doc, seclab_engine::default_patch(&registry));
        assert_eq!(
            loaded.info.name, "Wobble",
            "the MPC still matches the folder"
        );
        assert_eq!(loaded.problems.len(), 1);
        assert!(loaded.problems[0].contains(PATCH));
    }

    #[test]
    fn a_missing_patch_and_a_broken_manifest_fall_back_completely() {
        let t = Temp::new("missing");
        write_folder(&t.0, "{}", None);
        let registry = Registry::with_builtins();
        let loaded = load(Some(&t.0), &registry, info());
        assert_eq!(loaded.doc, seclab_engine::default_patch(&registry));
        assert_eq!(loaded.info, info());
        assert_eq!(loaded.problems.len(), 2, "{:?}", loaded.problems);
    }

    #[test]
    fn no_folder_means_the_built_in_plugin() {
        let registry = Registry::with_builtins();
        let loaded = load(None, &registry, info());
        assert_eq!(loaded.info, info());
        assert_eq!(loaded.doc, seclab_engine::default_patch(&registry));
        assert!(loaded.problems.is_empty());
    }

    #[test]
    fn the_patch_decides_instrument_or_effect() {
        let t = Temp::new("kind");
        let (_, ron) = example_patch();
        let effect_manifest = SDK_EXAMPLE.replace(r#""kind": "instrument""#, r#""kind": "effect""#);
        write_folder(&t.0, &effect_manifest, Some(&ron));
        let loaded = load(Some(&t.0), &Registry::with_builtins(), info());
        assert!(
            !loaded.info.is_effect,
            "an instrument patch stays an instrument"
        );
        assert!(loaded
            .problems
            .iter()
            .any(|p| p.contains("using the patch")));
    }
}
