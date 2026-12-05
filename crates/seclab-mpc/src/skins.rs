//! The MPC's touch-screen UI for a patch: `Plugin Skins/TUI.json` + `Q-Links.json` (+ the
//! folder's `version.xml`), generated in Rust from the patch's Panel — no Python at export.
//!
//! The JSON shapes are a port of the MPC Plugin SDK's `tools/gen_ui.py` (inMusic, MIT): tabs of a
//! 4 × 4 grid of controls (1280 × 628 tab area), a knob overlay on double-click / Enter, and the
//! 16 hardware Q-Links mapped onto each tab's grid in banks of four (one bank per column). The
//! output is byte-identical to `gen_ui.py` for the same layout (golden tests under
//! `tests/fixtures/skins/`).
//!
//! Layout ([`panel_pages`]): the Panel's modules in order, each on whole columns of the grid so
//! one Q-Link bank (a column of four knobs) never mixes two modules; a tab holds up to four
//! columns and is named after its first module. Controls hidden from the Panel are not host
//! parameters (see [`crate::params`]) and so never appear.
//!
//!
//! Controls ([`panel_looks`]): each is drawn the way the Panel draws it — a film-strip **knob**
//! or **fader** from the SDK's `mpc-red` UI kit (its PNGs ship in `ui-kit/` and are copied into
//! `Plugin Skins/` as used), or the MPC's generic **slider** where the inspector says slider.
//! A range symmetric about zero is drawn centre-zero (bipolar). Discrete parameters (switches,
//! menus) are not generated yet: a Panel switch is a knob here.

use std::fmt::Write as _;
use std::path::Path;

use seclab_core::NodeId;
use seclab_project::ProjectDoc;

use crate::params::ParamTable;

/// Slots per tab (a 4 × 4 grid).
pub const SLOTS: usize = 16;
/// Tabs the MPC supports.
pub const MAX_PAGES: usize = 32;
/// Tab names longer than this crowd the function-key buttons (SDK `ui-reference.md`).
pub const TAB_NAME_LEN: usize = 8;

/// Folder name of the skins inside a plugin folder.
pub const SKINS_DIR: &str = "Plugin Skins";

const SLOT_X: [i32; 4] = [23, 343, 663, 983];
const SLOT_Y: [i32; 4] = [45, 196, 346, 497];
const SLOT_W: i32 = 278;
const SLOT_H: i32 = 107;
const SCREEN_W: i32 = 1280;
const SCREEN_H: i32 = 628;
const QLINK_PAD: i32 = 10;
const FONT_BACKGROUND: &str = "ff1e1d1e";
const ACCENT: &str = "ffd31145";
const TEXT: &str = "ffffffff";
const MUTED: &str = "ff6a6a6c";
const FONT_NAME: &str = "Titillium Web";

/// Frames in every kit film strip (frame 0 = minimum, at the top).
const KIT_FRAMES: i64 = 127;
/// The kit knob's size in pixels (the MPC draws film strips unscaled).
const KIT_KNOB: i32 = 90;
/// The SDK's pre-rendered `mpc-red` UI-kit files SecLab draws with (`ui-kit/mpc-red/`, MIT; see
/// `NOTICE`). CI checks they are byte-identical to the pinned SDK's.
const KIT: [(&str, &[u8]); 4] = [
    (
        "knob_uni.png",
        include_bytes!("../ui-kit/mpc-red/knob_uni.png"),
    ),
    (
        "knob_bi.png",
        include_bytes!("../ui-kit/mpc-red/knob_bi.png"),
    ),
    (
        "fader_h_uni.png",
        include_bytes!("../ui-kit/mpc-red/fader_h_uni.png"),
    ),
    (
        "fader_h_bi.png",
        include_bytes!("../ui-kit/mpc-red/fader_h_bi.png"),
    ),
];

/// How a control is drawn on the MPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Widget {
    /// The MPC's generic name + value bar.
    Slider,
    /// A 90-pixel film-strip knob with the name and value to its right.
    Knob,
    /// A 248-pixel horizontal film-strip fader under a name / value header.
    Fader,
}

/// One host parameter's control: its widget, and whether it is drawn centre-zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look {
    pub widget: Widget,
    pub bipolar: bool,
}

impl Look {
    /// The generic slider (`gen_ui.py`'s control for a plain parameter name).
    pub const SLIDER: Self = Self {
        widget: Widget::Slider,
        bipolar: false,
    };

    /// The `gen_ui.py` component definition this control instantiates.
    fn definition(self) -> &'static str {
        match (self.widget, self.bipolar) {
            (Widget::Slider, _) => "sliderWithFocus",
            (Widget::Knob, false) => "knobUni",
            (Widget::Knob, true) => "knobBi",
            (Widget::Fader, false) => "faderUni",
            (Widget::Fader, true) => "faderBi",
        }
    }
}

/// The kit file a component definition draws with.
fn kit_file(definition: &str) -> Option<&'static str> {
    match definition {
        "knobUni" => Some("knob_uni.png"),
        "knobBi" => Some("knob_bi.png"),
        "faderUni" => Some("fader_h_uni.png"),
        "faderBi" => Some("fader_h_bi.png"),
        _ => None,
    }
}

/// One tab: a name and its 16 slots in reading order, each a host parameter index or empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub name: String,
    pub slots: Vec<Option<usize>>,
}

/// `gen_ui.py`'s layout without a `ui.json`: pages of 16 parameters in index order, named
/// `1`, `2`, ….
#[must_use]
pub fn auto_pages(params: usize) -> Vec<Page> {
    (0..params)
        .step_by(SLOTS)
        .enumerate()
        .map(|(n, start)| Page {
            name: (n + 1).to_string(),
            slots: (start..(start + SLOTS).min(params)).map(Some).collect(),
        })
        .collect()
}

/// The tabs for a patch, laid out from its Panel (see the module docs).
#[must_use]
pub fn panel_pages(doc: &ProjectDoc, table: &ParamTable) -> Vec<Page> {
    // Host parameters grouped by module, in host (= Panel module) order.
    let mut modules: Vec<(NodeId, Vec<usize>)> = Vec::new();
    for (index, p) in table.host_params().enumerate() {
        match modules.last_mut() {
            Some((node, controls)) if *node == p.node => controls.push(index),
            _ => modules.push((p.node, vec![index])),
        }
    }
    let mut pages: Vec<Page> = Vec::new();
    let mut used_columns = 4; // forces a first page
    for (node, controls) in modules {
        let tag = module_tag(doc, node);
        for chunk in controls.chunks(SLOTS) {
            let columns = chunk.len().div_ceil(4);
            if used_columns + columns > 4 {
                pages.push(Page {
                    name: tag.clone(),
                    slots: vec![None; SLOTS],
                });
                used_columns = 0;
            }
            let page = pages.last_mut().expect("a page was just pushed");
            for (i, &index) in chunk.iter().enumerate() {
                let (row, col) = (i % 4, used_columns + i / 4);
                page.slots[row * 4 + col] = Some(index);
            }
            used_columns += columns;
        }
    }
    for page in &mut pages {
        while page.slots.last() == Some(&None) {
            page.slots.pop();
        }
    }
    pages
}

/// Each host parameter's control, as the Panel draws it: the control type set in the structure
/// inspector (by default a fader for an envelope segment, a knob otherwise —
/// [`seclab_project::default_widget_label`]). A Panel slider is the MPC's generic slider; a
/// switch or XY pad is a knob until discrete parameters get switches. Bipolar = the parameter's
/// range is symmetric about zero (a detune, a modulation amount, a pan).
#[must_use]
pub fn panel_looks(doc: &ProjectDoc, table: &ParamTable) -> Vec<Look> {
    table
        .host_params()
        .map(|p| {
            let widget = match doc.node_widget_label(p.node, p.index, &p.key) {
                "slider" => Widget::Slider,
                "fader" => Widget::Fader,
                _ => Widget::Knob,
            };
            let bipolar = p.min < 0.0 && (p.min + p.max).abs() <= 1e-6 * p.max.abs();
            Look { widget, bipolar }
        })
        .collect()
}

/// The component definitions `pages` use, in first-use order, with the generic slider always
/// present (first when no control uses it) — `gen_ui.py`'s order.
fn definitions(pages: &[Page], looks: &[Look]) -> Vec<&'static str> {
    let mut used: Vec<&'static str> = Vec::new();
    for &index in pages.iter().flat_map(|p| p.slots.iter().flatten()) {
        let definition = look_of(looks, index).definition();
        if !used.contains(&definition) {
            used.push(definition);
        }
    }
    if !used.contains(&"sliderWithFocus") {
        used.insert(0, "sliderWithFocus");
    }
    used
}

fn look_of(looks: &[Look], index: usize) -> Look {
    looks.get(index).copied().unwrap_or(Look::SLIDER)
}

/// A module's tab name: the first word of its kind, numbered when the patch has several
/// (`Adsr 2`), at most [`TAB_NAME_LEN`] characters.
fn module_tag(doc: &ProjectDoc, node: NodeId) -> String {
    let kind = doc.node(node).map_or("", |n| n.kind.as_str());
    let word = kind.split(['-', '_']).next().unwrap_or(kind);
    let mut chars = word.chars();
    let mut tag: String = chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default();
    let same: Vec<NodeId> = doc
        .nodes
        .iter()
        .filter(|e| e.node.kind == kind)
        .map(|e| e.id)
        .collect();
    if same.len() > 1 {
        let ordinal = same.iter().position(|&n| n == node).unwrap_or(0) + 1;
        let suffix = format!(" {ordinal}");
        tag = tag
            .chars()
            .take(TAB_NAME_LEN - suffix.len())
            .collect::<String>()
            + &suffix;
    }
    tag.chars().take(TAB_NAME_LEN).collect()
}

/// `TUI.json` for `pages`; `names[i]` / `looks[i]` are host parameter `i`'s name and control
/// (a missing look is the generic slider).
#[must_use]
pub fn tui_json(pages: &[Page], names: &[String], looks: &[Look]) -> String {
    let mut defs: Vec<J> = definitions(pages, looks)
        .into_iter()
        .map(|d| kv(d, component(d)))
        .collect();
    defs.extend([
        kv(
            "knob overlay",
            overlay_component("KnobOverlay", knob_overlay_data(false)),
        ),
        kv(
            "knob overlay bipolar",
            overlay_component("KnobOverlay", knob_overlay_data(true)),
        ),
        kv(
            "menu overlay",
            overlay_component("MenuOverlay", menu_overlay_data()),
        ),
    ]);
    let tabs = pages
        .iter()
        .enumerate()
        .map(|(ti, page)| {
            obj(vec![
                ("version", J::Int(1)),
                ("tabName", s(&page.name)),
                ("fnKeyIndex", J::Int(ti as i64)),
                ("fnKeySubIndex", J::Int(0)),
                ("componentDefinition", tab_component(page, names, looks)),
                (
                    "qlinkBoundsData",
                    J::Arr(qlink_rects(page).into_iter().map(J::Str).collect()),
                ),
            ])
        })
        .collect();
    let page_data = obj(vec![
        ("version", J::Int(1)),
        (
            "componentDefinitions",
            obj(vec![
                ("version", J::Int(2)),
                ("importFiles", J::Arr(vec![])),
                ("localComponentDefinitions", J::Arr(defs)),
            ]),
        ),
        // Only discrete parameters get replacement strings; SecLab's are all continuous.
        ("replacementStrings", J::Arr(vec![])),
        ("info", complete_description()),
        ("tabs", J::Arr(tabs)),
    ]);
    dump(&obj(vec![("pageData", page_data)]))
}

/// `Q-Links.json` for `pages` over `params` host parameters.
#[must_use]
pub fn qlinks_json(pages: &[Page], params: usize) -> String {
    let entries = pages
        .iter()
        .enumerate()
        .map(|(ti, page)| {
            let mut assigned = [-1_i64; 16];
            for (i, slot) in page.slots.iter().enumerate() {
                if let Some(index) = slot {
                    let (row, col) = (i / 4, i % 4);
                    // Q-Link numbering: 13–16 on the top row … 1–4 on the bottom.
                    assigned[12 + col - 4 * row] = *index as i64;
                }
            }
            obj(vec![
                ("Tab", J::Int(ti as i64 + 1)),
                ("SubTab", J::Int(1)),
                ("Bank Direction", s("Column")),
                ("Q-Links", qlink_map(&assigned)),
            ])
        })
        .collect();
    let mut program = [-1_i64; 16];
    for (q, slot) in program.iter_mut().enumerate().take(params) {
        *slot = q as i64;
    }
    dump(&obj(vec![
        ("version", J::Int(4)),
        ("info", complete_description()),
        (
            "Screen Mode Q-Links",
            obj(vec![("version", J::Int(4)), ("map", J::Arr(entries))]),
        ),
        ("Program Mode Q-Links", qlink_map(&program)),
    ]))
}

/// The plugin folder's `version.xml`: the plugin version padded to four parts, and the
/// scripted-UI version the MPC supports (`0.1.0.0`; anything higher refuses to load).
#[must_use]
pub fn version_xml(version: &str) -> String {
    let mut parts: Vec<String> = version
        .trim()
        .split('.')
        .map(|p| {
            let digits: String = p.chars().take_while(char::is_ascii_digit).collect();
            if digits.is_empty() {
                "0".into()
            } else {
                digits
            }
        })
        .take(4)
        .collect();
    parts.resize(4, "0".into());
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<plugincontent version=\"1.0\">\n    \
         <version>{}</version>\n    <uiversion>0.1.0.0</uiversion>\n</plugincontent>\n",
        parts.join(".")
    )
}

/// Writes `Plugin Skins/TUI.json`, `Plugin Skins/Q-Links.json` (+ the UI-kit images the controls
/// use) and `version.xml` into the plugin folder `folder` for `doc`, laid out from its Panel.
/// Returns the number of tabs.
///
/// # Errors
///
/// Fails if the files cannot be written, or the patch needs more than [`MAX_PAGES`] tabs.
pub fn write(
    folder: &Path,
    doc: &ProjectDoc,
    table: &ParamTable,
    version: &str,
) -> std::io::Result<usize> {
    let pages = panel_pages(doc, table);
    if pages.len() > MAX_PAGES {
        return Err(std::io::Error::other(format!(
            "the patch needs {} tabs; the MPC shows at most {MAX_PAGES} (hide controls from the Panel)",
            pages.len()
        )));
    }
    let names: Vec<String> = table.host_params().map(|p| p.name.clone()).collect();
    let looks = panel_looks(doc, table);
    let skins = folder.join(SKINS_DIR);
    std::fs::create_dir_all(&skins)?;
    for file in definitions(&pages, &looks).into_iter().filter_map(kit_file) {
        let (_, bytes) = KIT
            .iter()
            .find(|(name, _)| *name == file)
            .expect("every kit file a definition draws with is embedded");
        std::fs::write(skins.join(file), bytes)?;
    }
    std::fs::write(skins.join("TUI.json"), tui_json(&pages, &names, &looks))?;
    std::fs::write(skins.join("Q-Links.json"), qlinks_json(&pages, names.len()))?;
    std::fs::write(folder.join("version.xml"), version_xml(version))?;
    Ok(pages.len())
}

// ---------------------------------------------------------------------------------------------
// The firmware's component shapes (gen_ui.py)
// ---------------------------------------------------------------------------------------------

fn qlink_map(values: &[i64; 16]) -> J {
    J::Obj(
        values
            .iter()
            .enumerate()
            .map(|(q, &v)| (format!("Q-Link {}", q + 1), J::Int(v)))
            .collect(),
    )
}

fn complete_description() -> J {
    obj(vec![
        ("version", J::Int(1)),
        ("type", s("CompleteDescription")),
    ])
}

fn action(on_action: &str, handler: &str, handle: &str, additional: &str) -> J {
    obj(vec![
        ("version", J::Int(1)),
        ("onAction", s(on_action)),
        ("handler", s(handler)),
        ("handleName", s(handle)),
        ("additionalData", s(additional)),
    ])
}

fn background_data(colour: &str) -> J {
    let side = || {
        obj(vec![
            ("version", J::Int(1)),
            ("colour", s(colour)),
            ("image", s("")),
        ])
    };
    obj(vec![
        ("version", J::Int(1)),
        ("focussed", side()),
        ("unfocussed", side()),
    ])
}

fn component_definition(actions: Vec<J>, children: Vec<J>, bg: &str, ignore_mouse: bool) -> J {
    obj(vec![
        ("version", J::Int(2)),
        ("actions", J::Arr(actions)),
        ("backgroundData", background_data(bg)),
        ("ignoreMousePresses", J::Bool(ignore_mouse)),
        ("disableCoarseDataWheel", J::Bool(false)),
        ("componentsData", J::Arr(children)),
    ])
}

struct Entry<'a> {
    name: &'a str,
    type_name: &'a str,
    data: J,
    bounds: String,
    accepts_focus: &'a str,
    show_invalid: &'a str,
    when_visible: &'a str,
    remap: Option<(&'a str, String)>,
}

fn entry(e: Entry<'_>) -> J {
    let map = e
        .remap
        .into_iter()
        .map(|(k, v)| obj(vec![("key", s(k)), ("value", J::Str(v))]))
        .collect();
    obj(vec![
        ("version", J::Int(2)),
        (
            "componentData",
            obj(vec![
                ("version", J::Int(1)),
                ("name", s(e.name)),
                ("type", s(e.type_name)),
                ("data", e.data),
            ]),
        ),
        (
            "handle remapping",
            obj(vec![("version", J::Int(1)), ("map", J::Arr(map))]),
        ),
        (
            "bounds",
            obj(vec![
                ("version", J::Int(1)),
                ("acceptsHWFocus", s(e.accepts_focus)),
                ("showWhenDataModelInvalid", s(e.show_invalid)),
                ("whenVisible", s(e.when_visible)),
                ("boundsType", s("Absolute")),
                ("bounds", J::Str(e.bounds)),
            ]),
        ),
    ])
}

/// The reusable component a definition name stands for.
fn component(definition: &str) -> J {
    let overlay = if definition.contains("Bi") {
        "knob overlay bipolar"
    } else {
        "knob overlay"
    };
    match (definition, kit_file(definition)) {
        ("knobUni" | "knobBi", Some(file)) => knob_component(file, overlay),
        ("faderUni" | "faderBi", Some(file)) => fader_component(file, overlay),
        _ => slider_component(overlay),
    }
}

/// A child drawn always, shown even when the data model is invalid (`gen_ui.py`'s defaults).
fn child(name: &str, type_name: &str, data: J, bounds: String) -> J {
    entry(Entry {
        name,
        type_name,
        data,
        bounds,
        accepts_focus: "No",
        show_invalid: "Show",
        when_visible: "Always",
        remap: None,
    })
}

fn focus_child() -> J {
    entry(Entry {
        name: "focus",
        type_name: "Focus",
        data: obj(vec![
            ("version", J::Int(1)),
            ("backgroundColour", s("19ffffff")),
            ("outlineColour", s(ACCENT)),
            ("backgroundInset", J::Float(4.0)),
            ("outlineThickness", J::Float(1.0)),
        ]),
        bounds: format!("0 0 {SLOT_W} {SLOT_H}"),
        accepts_focus: "No",
        show_invalid: "Show",
        when_visible: "WhenFocussed",
        remap: None,
    })
}

fn control_actions(overlay: &str) -> Vec<J> {
    vec![
        action("Mouse Down", "Q-Link", "Data", ""),
        action("Double Click", "Show Overlay", "Data", overlay),
        action("Enter Pressed", "Show Overlay", "Data", overlay),
    ]
}

fn slider_component(overlay: &str) -> J {
    let slider = child(
        "slider",
        "Slider",
        obj(vec![("version", J::Int(1)), ("handleName", s("Data"))]),
        "15 15 248 77".into(),
    );
    component_definition(
        control_actions(overlay),
        vec![focus_child(), slider],
        "00000000",
        false,
    )
}

fn filmstrip_data(image: &str, horizontal: bool) -> J {
    let mut pairs = vec![
        ("version", J::Int(if horizontal { 3 } else { 2 })),
        ("knobType", s("FilmStrip")),
        ("filmStrip", s(image)),
        ("numFrames", J::Int(KIT_FRAMES)),
        ("invert", J::Bool(false)),
    ];
    if horizontal {
        pairs.push(("dragOrientation", s("Horizontal")));
    }
    pairs.push(("handleName", s("Data")));
    obj(pairs)
}

fn label_data(label_type: &str, colour: &str, height: f64, justification: &str) -> J {
    obj(vec![
        ("version", J::Int(1)),
        (
            "textStyle",
            obj(vec![
                ("version", J::Int(1)),
                (
                    "font",
                    obj(vec![
                        ("version", J::Int(1)),
                        ("name", s(FONT_NAME)),
                        ("style", s("Regular")),
                        ("height", J::Float(height)),
                    ]),
                ),
                ("colour", s(colour)),
                ("justification", s(justification)),
                ("case", s("Original")),
            ]),
        ),
        ("type", s(label_type)),
        ("handleName", s("Data")),
    ])
}

/// A film-strip knob centred in the slot's height, the name and value to its right.
fn knob_component(image: &str, overlay: &str) -> J {
    let k = (SLOT_H - KIT_KNOB) / 2;
    let (tx, tw) = (k + KIT_KNOB + 12, 266 - k - KIT_KNOB - 12);
    let children = vec![
        focus_child(),
        child(
            "knob",
            "Knob",
            filmstrip_data(image, false),
            format!("{k} {k} {KIT_KNOB} {KIT_KNOB}"),
        ),
        child(
            "name",
            "Label",
            label_data("Name", MUTED, 26.0, "left"),
            format!("{tx} 12 {tw} 36"),
        ),
        child(
            "value",
            "Label",
            label_data("Value", TEXT, 30.0, "left"),
            format!("{tx} 52 {tw} 42"),
        ),
    ];
    component_definition(control_actions(overlay), children, "00000000", false)
}

/// A horizontal film-strip fader under a name / value header.
fn fader_component(image: &str, overlay: &str) -> J {
    let children = vec![
        focus_child(),
        child(
            "name",
            "Label",
            label_data("Name", MUTED, 24.0, "left"),
            "15 8 135 34".into(),
        ),
        child(
            "value",
            "Label",
            label_data("Value", TEXT, 26.0, "right"),
            "150 8 113 34".into(),
        ),
        child(
            "fader",
            "Knob",
            filmstrip_data(image, true),
            "15 54 248 36".into(),
        ),
    ];
    component_definition(control_actions(overlay), children, "00000000", false)
}

fn focus_lost() -> J {
    action("Focus Lost", "Focus Lost", "Focus Lost", "")
}

/// The firmware's overlay data carries `version` twice; kept as is.
fn knob_overlay_data(bipolar: bool) -> J {
    obj(vec![
        ("version", J::Int(2)),
        ("version", J::Int(1)),
        ("actions", J::Arr(vec![focus_lost()])),
        ("overlayType", s("Knob With Header")),
        ("scaleType", s("Linear")),
        (
            "polarityType",
            s(if bipolar { "Bipolar" } else { "Unipolar" }),
        ),
        ("showMinusSign", J::Bool(true)),
        ("handleName", s("Data")),
    ])
}

fn menu_overlay_data() -> J {
    obj(vec![
        ("version", J::Int(1)),
        ("version", J::Int(1)),
        ("actions", J::Arr(vec![focus_lost()])),
        ("withNumbers", J::Bool(false)),
        ("handleName", s("Data")),
    ])
}

fn overlay_component(type_name: &str, data: J) -> J {
    let overlay = child("overlay", type_name, data, "0 0 1280 800".into());
    component_definition(vec![], vec![overlay], FONT_BACKGROUND, true)
}

fn tab_component(page: &Page, names: &[String], looks: &[Look]) -> J {
    let children = page
        .slots
        .iter()
        .enumerate()
        .filter_map(|(i, slot)| {
            let index = (*slot)?;
            let (row, col) = (i / 4, i % 4);
            Some(entry(Entry {
                name: names.get(index).map_or("", String::as_str),
                type_name: look_of(looks, index).definition(),
                data: obj(vec![("version", J::Int(1)), ("handleName", s("Data"))]),
                bounds: format!("{} {} {SLOT_W} {SLOT_H}", SLOT_X[col], SLOT_Y[row]),
                accepts_focus: "Yes",
                show_invalid: "Hide",
                when_visible: "Always",
                remap: Some(("Data", format!("Parameter {index}"))),
            }))
        })
        .collect();
    component_definition(vec![], children, FONT_BACKGROUND, false)
}

/// One rectangle per grid column holding a control, enclosing that column's controls.
fn qlink_rects(page: &Page) -> Vec<String> {
    let used: Vec<(usize, usize)> = page
        .slots
        .iter()
        .enumerate()
        .filter(|(_, s)| s.is_some())
        .map(|(i, _)| (i / 4, i % 4))
        .collect();
    let mut columns: Vec<usize> = used.iter().map(|&(_, c)| c).collect();
    columns.sort_unstable();
    columns.dedup();
    columns
        .into_iter()
        .map(|c| {
            let rows: Vec<usize> = used.iter().filter(|u| u.1 == c).map(|u| u.0).collect();
            let top = SLOT_Y[*rows.iter().min().unwrap_or(&0)] - QLINK_PAD;
            let bottom = SLOT_Y[*rows.iter().max().unwrap_or(&0)] + SLOT_H + QLINK_PAD;
            let (x, y) = (SLOT_X[c] - QLINK_PAD, top);
            let (w, h) = (SLOT_W + 2 * QLINK_PAD, bottom - top);
            let (x2, y2) = ((x + w).min(SCREEN_W - 2), (y + h).min(SCREEN_H - 2));
            let (x, y) = (x.max(2), y.max(2));
            format!("{x} {y} {} {}", x2 - x, y2 - y)
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Ordered JSON with duplicate keys, printed exactly like gen_ui.py's writer
// ---------------------------------------------------------------------------------------------

enum J {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

fn s(text: &str) -> J {
    J::Str(text.to_owned())
}

fn obj(pairs: Vec<(&str, J)>) -> J {
    J::Obj(pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

fn kv(key: &str, value: J) -> J {
    obj(vec![("key", s(key)), ("value", value)])
}

fn dump(value: &J) -> String {
    let mut out = String::new();
    write_json(&mut out, value, 0);
    out.push('\n');
    out
}

fn write_json(out: &mut String, value: &J, indent: usize) {
    let pad = " ".repeat(indent);
    let inner = " ".repeat(indent + 4);
    match value {
        J::Int(v) => {
            let _ = write!(out, "{v}");
        }
        J::Float(v) => {
            // Python's repr: always a decimal point for whole numbers.
            let _ = write!(out, "{v:?}");
        }
        J::Bool(v) => out.push_str(if *v { "true" } else { "false" }),
        J::Str(text) => write_string(out, text, false),
        J::Arr(items) if items.is_empty() => out.push_str("[]"),
        J::Obj(pairs) if pairs.is_empty() => out.push_str("{}"),
        J::Arr(items) => {
            out.push_str("[\n");
            for (i, item) in items.iter().enumerate() {
                out.push_str(&inner);
                write_json(out, item, indent + 4);
                out.push_str(if i + 1 < items.len() { ",\n" } else { "\n" });
            }
            out.push_str(&pad);
            out.push(']');
        }
        J::Obj(pairs) => {
            out.push_str("{\n");
            for (i, (key, item)) in pairs.iter().enumerate() {
                out.push_str(&inner);
                write_string(out, key, true);
                out.push_str(": ");
                write_json(out, item, indent + 4);
                out.push_str(if i + 1 < pairs.len() { ",\n" } else { "\n" });
            }
            out.push_str(&pad);
            out.push('}');
        }
    }
}

/// A JSON string as Python's `json.dumps` writes it (`ascii`: `ensure_ascii=True`).
fn write_string(out: &mut String, text: &str, ascii: bool) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 || (ascii && !c.is_ascii()) => {
                let mut units = [0_u16; 2];
                for unit in c.encode_utf16(&mut units) {
                    let _ = write!(out, "\\u{unit:04x}");
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;
    use seclab_nodes::Registry;

    fn fixture(name: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/skins")
            .join(name);
        std::fs::read_to_string(path).unwrap()
    }

    /// Parameter names from the fixture `params.json` (what `host_sim dump` reported).
    fn fixture_names() -> Vec<String> {
        let v: serde_json::Value = serde_json::from_str(&fixture("params.json")).unwrap();
        v["params"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["name"].as_str().unwrap().to_owned())
            .collect()
    }

    fn example(name: &str) -> (ProjectDoc, ParamTable) {
        let ron = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../examples/{name}.ron")),
        )
        .unwrap();
        let doc = seclab_project::open_ron(&ron).unwrap();
        let table = ParamTable::for_doc(&doc, &Registry::with_builtins());
        (doc, table)
    }

    #[test]
    fn the_auto_layout_is_byte_identical_to_the_sdk_generator() {
        let names = fixture_names();
        let pages = auto_pages(names.len());
        assert_eq!(tui_json(&pages, &names, &[]), fixture("TUI.json"));
        assert_eq!(qlinks_json(&pages, names.len()), fixture("Q-Links.json"));
    }

    #[test]
    fn the_panel_layout_is_byte_identical_to_the_sdk_generator_given_it_as_ui_json() {
        // `panel-ui.json` is the layout below written as gen_ui.py's ui.json; `panel-TUI.json`
        // and `panel-Q-Links.json` are what gen_ui.py made of it.
        let (doc, table) = example("juno60");
        let names: Vec<String> = table.host_params().map(|p| p.name.clone()).collect();
        assert_eq!(names, fixture_names(), "the fixture params are juno60's");
        let pages = panel_pages(&doc, &table);
        let looks = panel_looks(&doc, &table);
        if std::env::var_os("UPDATE_FIXTURES").is_some() {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skins");
            std::fs::write(dir.join("panel-ui.json"), ui_json(&pages, &names, &looks)).unwrap();
        }
        assert_eq!(ui_json(&pages, &names, &looks), fixture("panel-ui.json"));
        assert_eq!(tui_json(&pages, &names, &looks), fixture("panel-TUI.json"));
        assert_eq!(
            qlinks_json(&pages, names.len()),
            fixture("panel-Q-Links.json")
        );
    }

    /// gen_ui.py's `ui.json` for `pages` (only used to produce the golden files): a slider is a
    /// plain name, a knob / fader an object with its widget and explicit polarity.
    fn ui_json(pages: &[Page], names: &[String], looks: &[Look]) -> String {
        let control = |i: usize| {
            let look = look_of(looks, i);
            let widget = match look.widget {
                Widget::Slider => return s(&names[i]),
                Widget::Knob => "knob",
                Widget::Fader => "fader",
            };
            let polarity = if look.bipolar { "bipolar" } else { "unipolar" };
            obj(vec![
                ("param", s(&names[i])),
                ("widget", s(widget)),
                ("polarity", s(polarity)),
            ])
        };
        let pages = pages
            .iter()
            .map(|p| {
                obj(vec![
                    ("name", s(&p.name)),
                    (
                        "controls",
                        J::Arr(
                            p.slots
                                .iter()
                                .map(|slot| slot.map_or_else(|| s("empty"), control))
                                .collect(),
                        ),
                    ),
                ])
            })
            .collect();
        dump(&obj(vec![("pages", J::Arr(pages))]))
    }

    #[test]
    fn a_module_keeps_its_own_columns_so_a_qlink_bank_never_mixes_modules() {
        for name in ["juno60", "minitaur", "first_synth", "tb303", "fm_ep"] {
            let (doc, table) = example(name);
            let pages = panel_pages(&doc, &table);
            let mut seen = vec![false; table.len()];
            for page in &pages {
                assert!(
                    !page.slots.is_empty() && page.slots.len() <= SLOTS,
                    "{name}"
                );
                assert!(
                    !page.name.is_empty() && page.name.chars().count() <= TAB_NAME_LEN,
                    "{name}: {:?}",
                    page.name
                );
                for col in 0..4 {
                    let nodes: std::collections::HashSet<NodeId> = (0..4)
                        .filter_map(|row| page.slots.get(row * 4 + col).copied().flatten())
                        .map(|i| table.get(i).unwrap().node)
                        .collect();
                    assert!(nodes.len() <= 1, "{name}: column {col} of {:?}", page.name);
                }
                for &i in page.slots.iter().flatten() {
                    assert!(!seen[i], "{name}: parameter {i} placed twice");
                    seen[i] = true;
                }
            }
            assert!(
                seen.iter().all(|&s| s),
                "{name}: every host parameter is placed"
            );
        }
    }

    #[test]
    fn controls_are_drawn_as_the_panel_draws_them() {
        let (mut doc, _) = example("juno60");
        let registry = Registry::with_builtins();
        let look = |doc: &ProjectDoc, kind: &str, key: &str| {
            let table = ParamTable::for_doc(doc, &registry);
            let looks = panel_looks(doc, &table);
            let i = table
                .host_params()
                .position(|p| doc.node(p.node).unwrap().kind == kind && p.key == key)
                .unwrap();
            looks[i]
        };
        let knob = |bipolar| Look {
            widget: Widget::Knob,
            bipolar,
        };
        // Defaults: envelope segments are faders, the rest knobs; ranges symmetric about zero
        // (a detune) are centre-zero.
        assert_eq!(
            look(&doc, "adsr", "attack_s"),
            Look {
                widget: Widget::Fader,
                bipolar: false
            }
        );
        assert_eq!(look(&doc, "ladder", "base_hz"), knob(false));
        assert_eq!(look(&doc, "pitch-osc", "detune_semitones"), knob(true));
        // The inspector's control type wins: a slider stays the generic slider.
        let ladder = doc
            .nodes
            .iter()
            .find(|n| n.node.kind == "ladder")
            .unwrap()
            .id;
        assert!(doc.set_node_widgets(ladder, vec!["slider".into(), "fader".into()]));
        assert_eq!(look(&doc, "ladder", "base_hz"), Look::SLIDER);
        assert_eq!(
            look(&doc, "ladder", "resonance"),
            Look {
                widget: Widget::Fader,
                bipolar: false
            }
        );
    }

    #[test]
    fn definitions_keep_first_use_order_and_always_offer_the_slider() {
        let page = Page {
            name: "A".into(),
            slots: vec![Some(0), Some(1), Some(2), None, Some(3)],
        };
        let knob = Look {
            widget: Widget::Knob,
            bipolar: false,
        };
        let fader_bi = Look {
            widget: Widget::Fader,
            bipolar: true,
        };
        let looks = [knob, fader_bi, knob, Look::SLIDER];
        assert_eq!(
            definitions(std::slice::from_ref(&page), &looks),
            ["knobUni", "faderBi", "sliderWithFocus"]
        );
        assert_eq!(
            definitions(std::slice::from_ref(&page), &[knob; 4]),
            ["sliderWithFocus", "knobUni"]
        );
        let tui = tui_json(
            std::slice::from_ref(&page),
            &["a", "b", "c", "d"].map(String::from),
            &looks,
        );
        assert!(tui.contains("\"filmStrip\": \"fader_h_bi.png\""), "{tui}");
        assert!(tui.contains("\"knob overlay bipolar\""));
    }

    #[test]
    fn tabs_are_named_after_their_first_module() {
        let (doc, table) = example("juno60");
        let pages = panel_pages(&doc, &table);
        assert!(pages.len() <= MAX_PAGES);
        assert!(
            pages.iter().any(|p| p.name.ends_with(" 2")),
            "repeated modules are numbered: {:?}",
            pages.iter().map(|p| &p.name).collect::<Vec<_>>()
        );
    }

    #[test]
    fn version_xml_pads_the_version_and_declares_the_ui_version() {
        let xml = version_xml("1.2");
        assert!(xml.contains("<version>1.2.0.0</version>"), "{xml}");
        assert!(xml.contains("<uiversion>0.1.0.0</uiversion>"));
        assert!(version_xml("0.1.0-beta.1").contains("<version>0.1.0.1</version>"));
        assert!(version_xml("1.2.3.4.5").contains("<version>1.2.3.4</version>"));
    }

    #[test]
    fn strings_are_escaped_like_python_json() {
        let mut out = String::new();
        write_string(&mut out, "a\"b\\c\n\u{1}é", false);
        assert_eq!(out, "\"a\\\"b\\\\c\\n\\u0001é\"");
        out.clear();
        write_string(&mut out, "é😀", true);
        assert_eq!(out, "\"\\u00e9\\ud83d\\ude00\"");
    }

    #[test]
    fn writing_a_folder_produces_the_three_files() {
        let (doc, table) = example("first_synth");
        let dir = std::env::temp_dir().join(format!("seclab-mpc-skins-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let tabs = write(&dir, &doc, &table, "1.0.0").unwrap();
        assert!(tabs >= 1);
        for f in [
            "Plugin Skins/TUI.json",
            "Plugin Skins/Q-Links.json",
            "version.xml",
        ] {
            assert!(dir.join(f).is_file(), "{f}");
        }
        let text = std::fs::read_to_string(dir.join("Plugin Skins/TUI.json")).unwrap();
        let tui: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(tui["pageData"]["tabs"].as_array().unwrap().len(), tabs);
        // Exactly the kit images the controls draw with are copied, byte for byte.
        for (file, bytes) in KIT {
            let path = dir.join("Plugin Skins").join(file);
            let used = text.contains(&format!("\"{file}\""));
            assert_eq!(path.is_file(), used, "{file}");
            if used {
                assert_eq!(std::fs::read(path).unwrap(), bytes, "{file}");
            }
        }
        assert!(dir.join("Plugin Skins/knob_uni.png").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
