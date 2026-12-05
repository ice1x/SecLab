//! "Export for MPC" (000276): a patch as a plugin folder the standalone Akai MPC loads from
//! `VST2 Plugins/` on a drive (inMusic MPC Plugin SDK, `docs/plugin-folder-format.md`):
//!
//! ```text
//! <Manufacturer> - VST - <Name>/
//!   plugin.json          name, manufacturer, version, kind, uid, I/O, file32/file64
//!                        (+ shortName / knobs / shiftKnobs for an effect: MPC Sample Knob FX)
//!   version.xml          plugin version + the scripted-UI version
//!   VST/<stem>-arm32.so  the template library for the 32-bit MPCs
//!   VST/<stem>-arm64.so  … and for the 64-bit ones
//!   Content/patch.vbp    the patch (RON), read by the library at load time
//!   Plugin Skins/        TUI.json + Q-Links.json, laid out from the patch's Panel
//! ```
//!
//! The two libraries are the release's `SecLab-<version>-MPC-templates.zip`; every export
//! copies them unchanged — the identity and patch live in the folder, not the binary. The
//! folder is assembled in a staging directory and moved into place only when complete, so a
//! failure never leaves a half-written plugin on the drive.

use std::path::{Path, PathBuf};

use seclab_mpc::knobfx::{short_plugin_name, KnobFx};
use seclab_mpc::params::ParamTable;
use seclab_mpc::synth::is_effect;
use seclab_nodes::Registry;
use serde_json::{json, Map, Value};

use crate::bundle::bundle_stem;
use crate::identity::{fnv1a32, PluginIdentity, BUILTIN_CLAP_ID};
use crate::ExportError;

/// The manufacturer every SecLab export shows on the MPC (the vendor of the CLAP exports too).
pub const MANUFACTURER: &str = "ice1x";
/// The folder the MPC scans at the root of a drive.
pub const VST2_PLUGINS: &str = "VST2 Plugins";
/// File names of the two template libraries (as `cross-build.sh` and the release name them).
pub const TEMPLATE_ARM32: &str = "seclab-mpc-arm32.so";
pub const TEMPLATE_ARM64: &str = "seclab-mpc-arm64.so";
/// Characters the MPC strips when it builds a plugin's folder name.
const ILLEGAL: &[char] = &[
    '"', '#', '@', ',', ';', ':', '<', '>', '*', '^', '|', '?', '\\', '/',
];

/// The two template libraries an export copies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MpcTemplates {
    pub arm32: PathBuf,
    pub arm64: PathBuf,
}

impl MpcTemplates {
    /// The templates in `dir`, under their release file names.
    #[must_use]
    pub fn in_dir(dir: &Path) -> Self {
        Self {
            arm32: dir.join(TEMPLATE_ARM32),
            arm64: dir.join(TEMPLATE_ARM64),
        }
    }
}

/// What an MPC export wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MpcExported {
    /// The plugin folder, inside `VST2 Plugins/`.
    pub folder: PathBuf,
    /// The four-character id the MPC knows the plugin by.
    pub uid: String,
    /// Loaded as an effect (the patch takes audio in) rather than an instrument.
    pub is_effect: bool,
    /// Touch-screen tabs generated from the Panel.
    pub tabs: usize,
    /// Host parameters (the Panel's controls).
    pub params: usize,
}

/// The MPC's id for an export: four printable characters derived from the CLAP id, so the same
/// name always gets the same id (an MPC project finds its plugin again after a re-export). The
/// first character is an uppercase letter: all-lowercase ids are reserved by convention.
#[must_use]
pub fn mpc_uid(identity: &PluginIdentity) -> String {
    const UPPER: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const ANY: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut h = fnv1a32(identity.clap_id.as_bytes());
    let mut uid = String::new();
    uid.push(char::from(UPPER[(h % 26) as usize]));
    h /= 26;
    for _ in 0..3 {
        uid.push(char::from(ANY[(h % 62) as usize]));
        h /= 62;
    }
    uid
}

/// The version an export declares: SecLab's own, without a pre-release tag (`0.1.0-beta.1` →
/// `0.1.0`) — the MPC expects digits and dots.
#[must_use]
pub fn plugin_version() -> String {
    let full = env!("CARGO_PKG_VERSION");
    full.split(['-', '+']).next().unwrap_or(full).to_owned()
}

/// `<Manufacturer> - VST - <Name>` with the characters the MPC strips removed.
#[must_use]
pub fn folder_name(name: &str) -> String {
    format!("{MANUFACTURER} - VST - {}", name.trim())
        .chars()
        .filter(|c| !ILLEGAL.contains(c) && !c.is_control())
        .collect()
}

/// `dest` itself when it already is a `VST2 Plugins` folder, else `dest/VST2 Plugins` (a drive
/// root or any folder the user copies to the drive later).
#[must_use]
pub fn plugins_dir(dest: &Path) -> PathBuf {
    if dest.file_name().is_some_and(|n| n == VST2_PLUGINS) {
        dest.to_path_buf()
    } else {
        dest.join(VST2_PLUGINS)
    }
}

/// Exports `patch_ron` as the MPC plugin `identity` into `dest` (a drive root or its
/// `VST2 Plugins` folder). Re-exporting the same name replaces the earlier folder.
///
/// # Errors
/// [`ExportError::Identity`] / [`ExportError::Reserved`] for a bad name,
/// [`ExportError::MissingTemplate`] when a template library is missing,
/// [`ExportError::Patch`] for a patch that does not parse, [`ExportError::Io`] on file errors.
pub fn export_mpc(
    identity: &PluginIdentity,
    patch_ron: &str,
    templates: &MpcTemplates,
    dest: &Path,
) -> Result<MpcExported, ExportError> {
    identity.validate()?;
    let stem = bundle_stem(&identity.name);
    if identity.clap_id == BUILTIN_CLAP_ID || stem.is_empty() {
        return Err(ExportError::Reserved);
    }
    for template in [&templates.arm32, &templates.arm64] {
        if !template.is_file() {
            return Err(ExportError::MissingTemplate(template.clone()));
        }
    }
    let doc = seclab_project::open_ron(patch_ron).map_err(|e| ExportError::Patch(e.to_string()))?;
    let table = ParamTable::for_doc(&doc, &Registry::with_builtins());
    let effect = is_effect(&doc);
    let uid = mpc_uid(identity);
    let slug: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let slug = slug.trim_matches('-').to_owned();
    let slug = if slug.is_empty() {
        uid.to_ascii_lowercase()
    } else {
        slug
    };
    let file32 = format!("VST/{slug}-arm32.so");
    let file64 = format!("VST/{slug}-arm64.so");

    let plugins = plugins_dir(dest);
    let target = plugins.join(folder_name(&identity.name));
    let stage = plugins.join(format!(".{}.partial", folder_name(&identity.name)));
    let io = |what: &str, path: &Path, e: std::io::Error| {
        ExportError::Io(format!("{what} {}: {e}", path.display()))
    };
    let _ = std::fs::remove_dir_all(&stage);
    let built = (|| {
        std::fs::create_dir_all(stage.join("VST")).map_err(|e| io("create", &stage, e))?;
        std::fs::create_dir_all(stage.join("Content")).map_err(|e| io("create", &stage, e))?;
        for (from, to) in [(&templates.arm32, &file32), (&templates.arm64, &file64)] {
            std::fs::copy(from, stage.join(to)).map_err(|e| io("copy", from, e))?;
        }
        let patch = stage.join(seclab_mpc::folder::PATCH);
        std::fs::write(&patch, patch_ron).map_err(|e| io("write", &patch, e))?;
        let tabs = seclab_mpc::skins::write(&stage, &doc, &table, &plugin_version())
            .map_err(|e| io("write the skins in", &stage, e))?;
        let manifest = manifest(identity, &uid, effect, &file32, &file64, &table);
        let path = stage.join(seclab_mpc::folder::MANIFEST);
        let text =
            serde_json::to_string_pretty(&manifest).map_err(|e| ExportError::Io(e.to_string()))?;
        std::fs::write(&path, text + "\n").map_err(|e| io("write", &path, e))?;
        Ok(tabs)
    })();
    let tabs = match built {
        Ok(tabs) => tabs,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&stage);
            return Err(e);
        }
    };
    if target.exists() {
        std::fs::remove_dir_all(&target).map_err(|e| io("replace", &target, e))?;
    }
    std::fs::rename(&stage, &target).map_err(|e| io("install", &target, e))?;
    Ok(MpcExported {
        folder: target,
        uid,
        is_effect: effect,
        tabs,
        params: table.len(),
    })
}

/// `plugin.json` for an export.
fn manifest(
    identity: &PluginIdentity,
    uid: &str,
    effect: bool,
    file32: &str,
    file64: &str,
    table: &ParamTable,
) -> Value {
    let mut m = Map::new();
    m.insert("name".into(), identity.name.trim().into());
    m.insert("manufacturer".into(), MANUFACTURER.into());
    m.insert("version".into(), plugin_version().into());
    m.insert("format".into(), "vst2".into());
    m.insert(
        "kind".into(),
        if effect { "effect" } else { "instrument" }.into(),
    );
    m.insert("uid".into(), uid.into());
    m.insert("numInputs".into(), json!(if effect { 2 } else { 0 }));
    m.insert("numOutputs".into(), json!(2));
    m.insert("file32".into(), file32.into());
    m.insert("file64".into(), file64.into());
    if effect {
        m.insert("shortName".into(), short_plugin_name(&identity.name).into());
        for (key, value) in KnobFx::for_table(table).manifest_keys() {
            m.insert(key.into(), value);
        }
    }
    Value::Object(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use seclab_mpc::folder::{self, Manifest};

    struct Temp(PathBuf);
    impl Temp {
        fn new(tag: &str) -> Self {
            static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "seclab-mpc-export-{tag}-{}-{n}",
                std::process::id()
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

    fn templates(dir: &Path) -> MpcTemplates {
        std::fs::write(dir.join(TEMPLATE_ARM32), b"\x7fELF arm32 template").unwrap();
        std::fs::write(dir.join(TEMPLATE_ARM64), b"\x7fELF arm64 template").unwrap();
        MpcTemplates::in_dir(dir)
    }

    fn example(name: &str) -> String {
        std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../examples/{name}.ron")),
        )
        .unwrap()
    }

    fn effect_ron() -> String {
        std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../seclab-mpc/tests/fixtures/crusher-fx.vbp"),
        )
        .unwrap()
    }

    #[test]
    fn an_instrument_export_is_a_complete_plugin_folder_the_library_reads_back() {
        let tmp = Temp::new("inst");
        let t = templates(&tmp.0);
        let drive = tmp.0.join("drive");
        let id = PluginIdentity::for_name("Acid Bass").unwrap();
        let ron = example("tb303");
        let out = export_mpc(&id, &ron, &t, &drive).unwrap();

        assert_eq!(
            out.folder,
            drive.join("VST2 Plugins/ice1x - VST - Acid Bass")
        );
        assert!(!out.is_effect);
        assert!(out.tabs >= 1 && out.params > 0);
        for f in [
            "VST/acid-bass-arm32.so",
            "VST/acid-bass-arm64.so",
            "Content/patch.vbp",
            "Plugin Skins/TUI.json",
            "Plugin Skins/Q-Links.json",
            "version.xml",
            "plugin.json",
        ] {
            assert!(out.folder.join(f).is_file(), "{f}");
        }
        assert_eq!(
            std::fs::read(out.folder.join("VST/acid-bass-arm64.so")).unwrap(),
            b"\x7fELF arm64 template",
            "templates are copied unchanged"
        );
        assert_eq!(
            std::fs::read_to_string(out.folder.join("Content/patch.vbp")).unwrap(),
            ron
        );

        // The MPC library reads exactly this identity and patch back from the folder.
        let manifest =
            Manifest::parse(&std::fs::read_to_string(out.folder.join("plugin.json")).unwrap())
                .unwrap();
        assert_eq!(manifest.name, "Acid Bass");
        assert_eq!(manifest.manufacturer, MANUFACTURER);
        assert_eq!(
            manifest.uid,
            seclab_mpc::abi::fourcc(out.uid.as_bytes().try_into().unwrap())
        );
        let loaded = folder::load(
            Some(&out.folder),
            &Registry::with_builtins(),
            seclab_mpc::default_info(),
        );
        assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
        assert_eq!(loaded.info.name, "Acid Bass");
        assert_eq!(loaded.info.vendor, MANUFACTURER);
        assert!(!loaded.info.is_effect);
        let json: Value =
            serde_json::from_str(&std::fs::read_to_string(out.folder.join("plugin.json")).unwrap())
                .unwrap();
        assert_eq!(json["kind"], "instrument");
        assert_eq!(json["numInputs"], 0);
        assert!(
            json.get("knobs").is_none(),
            "instruments get no Knob FX mapping"
        );
    }

    #[test]
    fn an_effect_export_takes_audio_in_and_maps_the_knob_fx() {
        let tmp = Temp::new("fx");
        let t = templates(&tmp.0);
        let id = PluginIdentity::for_name("Crusher").unwrap();
        let vst2 = tmp.0.join("card/VST2 Plugins");
        let out = export_mpc(&id, &effect_ron(), &t, &vst2).unwrap();
        assert_eq!(
            out.folder,
            vst2.join("ice1x - VST - Crusher"),
            "a VST2 Plugins folder is used as is"
        );
        assert!(out.is_effect);
        let json: Value =
            serde_json::from_str(&std::fs::read_to_string(out.folder.join("plugin.json")).unwrap())
                .unwrap();
        assert_eq!(json["kind"], "effect");
        assert_eq!(json["numInputs"], 2);
        assert_eq!(json["shortName"], "Crusher");
        assert_eq!(json["knobs"].as_array().unwrap().len(), 3);
        assert_eq!(json["shiftKnobs"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn the_same_name_gets_the_same_id_and_replaces_the_earlier_folder() {
        let tmp = Temp::new("again");
        let t = templates(&tmp.0);
        let drive = tmp.0.join("drive");
        let id = PluginIdentity::for_name("Pad").unwrap();
        let first = export_mpc(&id, &example("juno60"), &t, &drive).unwrap();
        std::fs::write(first.folder.join("stale.txt"), "old").unwrap();
        let second = export_mpc(&id, &example("first_synth"), &t, &drive).unwrap();
        assert_eq!(first.uid, second.uid);
        assert_eq!(first.folder, second.folder);
        assert!(
            !second.folder.join("stale.txt").exists(),
            "the earlier export is replaced"
        );
        assert_eq!(
            std::fs::read_to_string(second.folder.join("Content/patch.vbp")).unwrap(),
            example("first_synth")
        );
        let names: Vec<_> = std::fs::read_dir(plugins_dir(&drive)).unwrap().collect();
        assert_eq!(names.len(), 1, "no staging folder is left behind");
    }

    #[test]
    fn missing_templates_bad_patches_and_reserved_names_install_nothing() {
        let tmp = Temp::new("fail");
        let drive = tmp.0.join("drive");
        let id = PluginIdentity::for_name("Lead").unwrap();
        let missing = MpcTemplates::in_dir(&tmp.0.join("nowhere"));
        assert!(matches!(
            export_mpc(&id, &example("tb303"), &missing, &drive),
            Err(ExportError::MissingTemplate(p)) if p.ends_with(TEMPLATE_ARM32)
        ));
        let t = templates(&tmp.0);
        assert!(matches!(
            export_mpc(&id, "not a patch", &t, &drive),
            Err(ExportError::Patch(_))
        ));
        assert!(matches!(
            export_mpc(&PluginIdentity::builtin(), &example("tb303"), &t, &drive),
            Err(ExportError::Reserved)
        ));
        let left = std::fs::read_dir(plugins_dir(&drive)).map_or(0, Iterator::count);
        assert_eq!(left, 0, "nothing was installed");
    }

    #[test]
    fn ids_are_four_printable_characters_starting_uppercase_and_spread() {
        let mut seen = std::collections::HashSet::new();
        for i in 0..2_000 {
            let id = PluginIdentity::for_name(&format!("Patch {i}")).unwrap();
            let uid = mpc_uid(&id);
            assert_eq!(uid.len(), 4);
            assert!(uid.chars().next().unwrap().is_ascii_uppercase());
            assert!(uid.chars().all(|c| c.is_ascii_alphanumeric()));
            seen.insert(uid);
        }
        assert!(
            seen.len() > 1_990,
            "few collisions over 2000 names ({})",
            seen.len()
        );
    }

    #[test]
    fn the_declared_version_is_digits_and_dots() {
        let v = plugin_version();
        assert!(
            !v.is_empty() && v.chars().all(|c| c.is_ascii_digit() || c == '.'),
            "{v}"
        );
    }

    #[test]
    fn folder_names_drop_the_characters_the_mpc_strips() {
        assert_eq!(folder_name("Acid Bass"), "ice1x - VST - Acid Bass");
        assert_eq!(folder_name("  A/B: \"C\"?  "), "ice1x - VST - AB C");
        assert_eq!(
            plugins_dir(Path::new("/Volumes/MPC")),
            Path::new("/Volumes/MPC/VST2 Plugins")
        );
        assert_eq!(
            plugins_dir(Path::new("/Volumes/MPC/VST2 Plugins")),
            Path::new("/Volumes/MPC/VST2 Plugins")
        );
    }
}
