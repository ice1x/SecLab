# SecLab — roadmap & backlog

The high-level epics and the detailed task checklist for SecLab. This is the single
source of truth for what is planned and done; the [README](../README.md) links here.

## 🗺️ Roadmap (epics)

1. Project infrastructure & CI
2. Core: DSP graph engine
3. Node library
4. Node editor (UI like Reaktor)
5. Project serialization
6. Standalone audio runtime
7. Plugin export (CLAP → VST3/AU)
8. Parameters, automation, presets
9. WebUI (future)
10. Documentation & release
11. Patch/preset library on drevo (optional)
12. AI assistant (planned from the start) — generate/edit patches from a description

> **The AI assistant is a cross-cutting feature, not a "late add-on."** The LLM
> provider abstraction and the text representation of the graph are laid down early
> (in parallel with the core), so the whole editor is designed for the human + assistant
> pair from the outset. Default models — Claude (Anthropic) behind the provider
> abstraction. The AI **proposes** edits; they are applied as ordinary undoable commands
> with preview — the engine stays the source of truth.

## ✅ Tasks (backlog)

Format: `- [ ] NNNNNN — description`. Numbers are global and unique, order = rough
implementation order. Every task with code must include tests
(**TDD**: test → implementation → integration). Legend: 🧩 subtask · 🧪 tests are part of
the definition of done.

### Epic 1 — Project infrastructure & CI

- [x] 000001 — Initialize the Cargo workspace (`Cargo.toml` with members: `seclab-core`, `seclab-nodes`, `seclab-project`, `seclab-runtime`, `seclab-editor`, `seclab-standalone`, `seclab-plugin`)
- [x] 000002 — Update `.gitignore` for Rust (`/target`, `Cargo.lock` policy, `*.rs.bk`)
- [x] 000003 — Set up `rustfmt.toml` and `clippy` (deny warnings) as the repo standard
- [x] 000004 — Set up CI (GitHub Actions): `cargo test`, `cargo clippy -D warnings`, `cargo fmt --check`
- [x] 000005 — CI matrix across OSes: Linux, macOS, Windows
- [x] 000006 — 🧩 Configure dependency caching in CI (faster builds)
- [x] 000007 — Add `CONTRIBUTING.md` with TDD/SOLID rules and branch workflow
- [x] 000008 — Crate stubs: each crate compiles and has an empty passing test 🧪
- [x] 000009 — Set up `cargo-nextest` (optional) for fast test runs — [`.config/nextest.toml`](.config/nextest.toml) (default + `ci` profiles; targeted auto-retries for the load-sensitive timing tests)
- [x] 000010 — Set up test coverage measurement (`cargo-llvm-cov`) in CI — non-blocking advisory `coverage` job in [ci.yml](.github/workflows/ci.yml) (baseline ~85% line coverage)
- [x] 000258 — **Move CI from the self-hosted Mac to GitHub-hosted runners** — now the repo is public, hosted macOS minutes are free, so [ci.yml](.github/workflows/ci.yml) runs every job on `macos-14` (Apple Silicon/ARM64) instead of `[self-hosted, macOS, ARM64]`. Each job installs its toolchain (`dtolnay/rust-toolchain`) and caches the build (`Swatinem/rust-cache`); `plugin-validate` `cargo install`s + caches `clap-validator`; `coverage` installs `cargo-llvm-cov`. Unblocker: `seclab-library`'s `drevo` dependency moved from an absolute local path to a **pinned git rev** (Cargo resolves optional deps for the lockfile even when their feature is off, so the old path broke every workspace command on a machine without it); local live-dev uses an uncommitted `[patch]` in SecLab's root `Cargo.toml` (not a global `~/.cargo/config.toml` `paths` override, which hijacks `drevo` in every other checkout on the machine). Removes the dependency on the developer's Mac being online.
- [x] 000260 — **CI runners `macos-14` → `macos-15`** — GitHub Actions retired the macOS 14 images on 2026-11-02 ([runner-images#13518](https://github.com/actions/runner-images/issues/13518)); the first push to main afterwards failed every job in 0 s ("The configuration 'macos-14-arm64-us-default' is not supported"). All [ci.yml](.github/workflows/ci.yml) jobs moved to `macos-15` (Apple Silicon), the clap-validator cache key follows the image, and the workflow header documents that the image label is a perishable pin to bump on the next retirement announcement

### Epic 2 — Core: DSP graph engine (`seclab-core`)

- [x] 000011 — Design the data model: `Node`, `Port`, `Edge`, `Graph` (interfaces/traits, SOLID) 🧪
- [x] 000012 — Port types and compatibility rules: `Audio`, `Control/CV`, `Event/MIDI` 🧪
- [x] 000013 — `Node` trait (process contract, in/out, state) as the extension point 🧪
- [x] 000014 — Add/remove nodes and connections with validation 🧪
- [x] 000015 — Cycle detection in the graph (forbid invalid feedback loops) 🧪
- [x] 000016 — Topological sort for processing order 🧪
- [x] 000017 — Processing scheduler: traverse the graph over sample buffers 🧪
- [x] 000018 — Audio buffer model (block size, channels, allocation outside the RT thread) 🧪
- [x] 000019 — Node parameter model (ranges, units, defaults, normalization) 🧪
- [x] 000020 — 🧩 Allowed feedback via an explicit delay node (feedback delay) 🧪
- [x] 000021 — Handle sample rate / block size and their on-the-fly changes 🧪
- [x] 000022 — Graph diagnostics: clear errors (incompatible ports, dangling inputs) 🧪
- [x] 000023 — Core benchmarks (`criterion`) on typical graphs

### Epic 3 — Node library (`seclab-nodes`)

- [x] 000024 — Generator: oscillator (sine/saw/square/triangle) with anti-aliasing 🧪
- [x] 000025 — Noise generator (white/pink) 🧪
- [x] 000026 — Filter: biquad (LP/HP/BP/notch) 🧪
- [x] 000027 — Filter: state-variable / ladder 🧪
- [x] 000028 — ADSR envelope 🧪
- [x] 000029 — LFO (with tempo sync) 🧪
- [x] 000030 — Math nodes: add/mul/mix/gain/clamp 🧪
- [x] 000031 — Routing nodes: splitter, merger, selector 🧪
- [x] 000032 — Audio I/O nodes: plugin in/out (channels) 🧪
- [x] 000033 — MIDI input: note on/off → gate/pitch/velocity 🧪
- [x] 000034 — Polyphony / voices (voice allocation) 🧪
- [x] 000035 — Effects: delay, reverb (basic) 🧪
- [x] 000036 — Effect: distortion / waveshaper 🧪
- [x] 000037 — 🧩 Node registry (registration + metadata for the UI: name, ports, category)
- [x] 000038 — Macro-node (nested subgraph as a single node) — the foundation for the Reaktor style 🧪
- [x] 000131 — VCA node (control-modulated amplifier `out = in·(bias + amount·cv)`): the first CV-consuming node, so an LFO/envelope can actually modulate audio (unblocks the modulation matrix and the tremolo example) 🧪
- [x] 000132 — VCF node (voltage-controlled filter): a biquad whose cutoff a control input sweeps (`cutoff = base_hz + amount_hz·cv`) — the README MVP's "LFO on cutoff", with a live filter-sweep example 🧪
- [x] 000133 — VCO node (control-modulated oscillator pitch): an oscillator whose frequency a control input sweeps exponentially (`freq = base_hz·2^(amount_oct·cv)`, 1 V/oct) — the pitch leg of modulation alongside VCA/VCF, so an LFO/envelope can vibrato or sweep pitch, with a live vibrato example 🧪

### Epic 4 — Node editor / UI (`seclab-editor`, egui)

- [x] 000039 — `egui` window shell + infinite canvas (pan/zoom) 🧪
- [x] 000040 — Node rendering (title, ports, body, selection) 🧪
- [x] 000041 — Draw and create wires by drag-and-drop between ports 🧪
- [x] 000042 — Connection validation while dragging (highlight compatible ports) 🧪
- [x] 000043 — Node palette/search and adding to the canvas from the registry 🧪
- [x] 000044 — Property inspector for the selected node (edit parameters) 🧪
- [x] 000045 — Select, move, delete, copy/paste nodes 🧪
- [x] 000046 — Undo/redo (command stack) 🧪
- [x] 000047 — Enter a macro-node and navigate the subgraph hierarchy 🧪
- [x] 000048 — Live visualizations: level meter, oscilloscope, spectrum 🧪
- [x] 000049 — Control widgets: knob, slider, switch, XY-pad (mapped to parameters) 🧪
- [x] 000050 — Grid/alignment/auto-layout of nodes 🧪
- [x] 000051 — Theme and "better than Reaktor" styling (visual polish)

### Epic 5 — Project serialization (`seclab-project`)

> Layer separation: **a single exported patch** = a flat RON file (embedded into the
> plugin, no DB dependency). The editor's **patch/preset/module library** = optional
> `drevo` (see Epic 11). RON is the source of truth; drevo stores links/metadata and
> does not replace the project file.

- [x] 000052 — Project file format (graph + node positions + parameters): **RON** via `serde` (decided) 🧪
- [x] 000053 — Save/Load a project with round-trip tests 🧪
- [x] 000054 — Format versioning and migrations 🧪
- [x] 000055 — Export/import a single macro-node as a reusable module 🧪
- [x] 000056 — Validate a loaded file (robustness to corrupt/foreign data) 🧪

### Epic 6 — Standalone audio runtime (`seclab-runtime`, `seclab-standalone`)

- [x] 000057 — RT graph executor: no allocations/locks in the audio thread 🧪
- [x] 000058 — Double buffering / thread-safe delivery of graph edits into the RT thread 🧪
- [x] 000059 — `cpal` integration: audio output to the default device
- [x] 000060 — Choose audio device, sample rate, buffer size in the UI 🧪
- [x] 000061 — MIDI input from a device (`midir`) in standalone 🧪
- [x] 000062 — Wire editor + runtime together: graph changes are "audible" in real time 🧪
- [x] 000063 — Monitor CPU load and xruns 🧪

### Epic 7 — Plugin export (`seclab-plugin`: CLAP → VST3/AU)

- [x] 000064 — `nih-plug` plugin scaffold, **CLAP** export, load the serialized graph 🧪
- [x] 000065 — Route plugin parameters (host automation) into graph parameters 🧪
- [x] 000066 — Handle MIDI/notes from the host in the plugin runtime 🧪
- [x] 000067 — Embed the GUI (egui editor or a simplified run-view) into the plugin window — egui run-view behind the `gui` feature (`nih_plug_egui`): shows the loaded patch (nodes by kind, edges) and live parameter values; wrapped bundles build with it, `validate()`/CI clap-validator stay editor-free 🧪
- [x] 000068 — Save/restore plugin state in the host (preset state) 🧪
- [x] 000069 — Integrate `clap-wrapper`: build **VST3** from CLAP 🧪
- [x] 000070 — Integrate `clap-wrapper`: build **AUv2** (macOS) from CLAP 🧪
- [x] 000071 — Build the standalone app via `clap-wrapper` 🧪
- [x] 000072 — Export script/`xtask`: project graph → ready plugin bundle in one command 🧪
- [x] 000073 — Plugin validation: `clap-validator`, `pluginval` (VST3/AU) in CI *(clap-validator live in CI; pluginval joins when VST3/AU exports land — 000069/000070)*
- [x] 000074 — Test loading the exported plugin in a real host (Reaper/Logic) — checklist
- [x] 000075 — Sign/notarize the AU bundle on macOS (document the process)

### Epic 8 — Parameters, automation, presets

- [x] 000076 — Mapping system: UI widget ↔ graph parameter ↔ host parameter 🧪
- [x] 000077 — Parameter smoothing (declick/ramp) in RT 🧪
- [x] 000078 — Presets: save/load a set of parameter values 🧪
- [x] 000079 — Preset bank and switching from UI/host 🧪
- [x] 000080 — Modulation matrix (sources → destinations) 🧪
- [x] 000188 — 🐛 **Live parameter updates (no rebuild click)** — turning a knob during playback
  corrupted the sound: every parameter change (a knob move or automation) rebuilt the **whole**
  engine and swapped it in, resetting each processor's DSP state (oscillator phase, filter memory,
  envelope stage) — a click per rebuild, ~60/s while dragging. Parameters now update the **running**
  engine in place. `Processor::set_params` (default no-op → `false`) writes a node's fields without
  touching its state; `RtEngine::set_node_params` / `set_doc_params` (with `alias_doc_ids` mapping
  document ids, from the builder) route an update by id; the plugin's `process` applies each changed
  node's values live on the audio thread (allocation-free, gathered on the stack) and only rebuilds
  for a node without live support or a structural edit. Implemented for every param-bearing node in
  the default voice (ladder, pitch-osc, attenuvert/cv-attenuvert, adsr, vca, glide, lfo). Tested:
  `set_params` retunes the ladder while keeping its filter memory (vs `reset`), the default-patch
  kinds all report live support (others fall back), the engine routes a live update by node id, and
  a default-patch node updates by its document id. 🧪

### Epic 9 — WebUI (future)

- [x] 000081 — Build `seclab-editor` to **WASM** (egui/eframe web target) — proof of concept
- [x] 000082 — Edit the graph in the browser (no audio) with serialization
- [x] 000083 — Audio prototype in the browser via WebAudio/AudioWorklet (engine in WASM) — the nih-plug-free [`seclab-engine`](crates/seclab-engine) core compiles to wasm; a runnable AudioWorklet demo + headless Node smoke test live in [`web/audio`](web/audio) 🧪
- [x] 000084 — Define the web/native runtime boundary and a shared project format

### Epic 10 — Documentation, examples, release

- [x] 000085 — User guide: build your first plugin (osc→filter→envelope→out) — [docs/first-plugin.md](docs/first-plugin.md), backed by the tested `examples/first_synth.ron` patch
- [x] 000086 — Node reference (auto-generated from the registry: categories, ports, parameters)
- [x] 000087 — A set of example projects (synth, delay effect, dual-osc unison, LFO tremolo, LFO filter sweep) 🧪
- [x] 000088 — Developer guide: how to add your own node (`Processor` trait + registration) — [docs/adding-a-node.md](docs/adding-a-node.md), with a compile-tested example in `crates/seclab-nodes/tests/custom_node.rs` 🧪
- [x] 000089 — Screencast/GIF of the UI for the README — [`docs/images/tour.gif`](images/tour.gif), captured by `cargo xtask readme-tour` (the standalone's self-screenshot mode over six factory patches → a looping GIF; `xtask/src/tour.rs`)
- [x] 000090 — Set up releases: build VST3/AU/standalone bundles for all OSes in CI — [`.github/workflows/release.yml`](.github/workflows/release.yml) runs three independent legs on GitHub-hosted runners on a `v*` tag (or manual dispatch): **macOS** (`macos-15`: CLAP + VST3 + AUv2 via clap-wrapper + wrapped standalone `.app`, via the `cargo xtask` bundle commands), **Linux** (`ubuntu-latest`: CLAP with the embedded editor + native `seclab-standalone`), **Windows** (`windows-latest`: the same two). Each leg zips its bundles together with `LICENSE`/`NOTICE`/`EULA-BETA.md` and uploads `SecLab-{macos-arm64,linux-x86_64,windows-x86_64}`; macOS code-signing/notarization still run only when the `DEVELOPER_ID`/`NOTARY_PROFILE` secrets are set (see [docs/releasing.md](docs/releasing.md)). Follow-ups split out: 000262 (Linux/Windows VST3 wrappers), 000263 (signing on a hosted runner)
- [x] 000261 — **Linux/Windows CI legs** — the manually-dispatched `cross-platform.yml` (parked while hosted-runner billing was broken) is folded into [ci.yml](.github/workflows/ci.yml) as an advisory, PR-only `clippy & test (ubuntu-latest / windows-latest)` matrix job that also builds the plugin with `--features gui`; Linux installs `libasound2-dev` (alsa-sys needs `alsa.pc` for cpal/midir) + `libx11-dev libx11-xcb-dev libgl-dev` (the `x11` crate behind baseview, xlib/xlib_xcb/glx features). Its first runs caught two real portability bugs: the `modules_dir_from` unit test used a literal `/data/root`, which is not an absolute path on Windows (no drive letter) — now built from `std::env::temp_dir()`; the `docs/nodes.md` byte-equality guard saw CRLF on Windows (git `autocrlf`) — fixed by a repo-wide `.gitattributes` (`* text=auto eol=lf`) plus line-ending-neutral comparison in the test; and `seclab_project::to_ron` itself emitted CRLF on Windows (`ron::PrettyConfig::default()` uses the platform newline), so a patch saved there differed byte-for-byte — the patch format now pins `"\n"` via a shared `io::ron_pretty()`, with tests. Also hardened xtask: a CI cache restored a hollow `target/clap-wrapper` (no `CMakeLists.txt`) and the bare `exists()` check skipped the clone — the checkout is now validated by its `CMakeLists.txt` and re-cloned if hollow. Promote the job to a required check once it has stayed green for a while
- [x] 000262 — Linux/Windows VST3 bundles via clap-wrapper — `cargo xtask bundle-vst3` now runs on all three OSes: it finds the wrapper output in each platform's layout (macOS: the build dir; Linux: a `Release/` bundle folder; Windows: a `.vst3` bundle folder under `Release/`, or a single DLL if clap-wrapper is configured that way), copies a bundle dir or a single file, prints per-OS install folders (`~/.vst3` + `~/.clap`; `%COMMONPROGRAMFILES%\VST3` + `\CLAP`), and refuses AUv2/wrapped-`.app` off macOS with a clear message. The Linux/Windows release legs ship `seclab-plugin.vst3`. Also fixed: the `.clap` lookup is by exact name (`seclab-plugin.clap`), not "first `.clap` in the folder", which had picked a stale pre-rename `vb-plugin.clap` for `validate`/`export`
- [ ] 000263 — Sign the hosted-runner release artifacts — macOS: import the Developer ID certificate + notary credentials from secrets into the job's temporary keychain before `cargo xtask sign`/`notarize` (an Apple Developer account is the owner's action); Windows: Authenticode signing of the standalone/CLAP
- [x] 000091 — Versioning and CHANGELOG — [CHANGELOG.md](CHANGELOG.md) (Keep a Changelog; documents the crate SemVer vs. the separate project format version), guarded by a test tying it to `seclab_project::FORMAT_VERSION` 🧪
- [x] 000092 — MVP release: working export of a minimal synth to VST3 + AU — `cargo xtask bundle-vst3` / `bundle-auv2` wrap the CLAP into loadable VST3/AU bundles carrying the default synth patch; the AU passes Apple's `auval` in CI (`au validate` job) and the VST3/CLAP pass `clap-validator`; the release workflow packages both (see [docs/releasing.md](docs/releasing.md)) 🧪
- [x] 000259 — Freeware beta EULA for the official binaries — [EULA-BETA.md](EULA-BETA.md): the source stays under PolyForm Strict (`LICENSE`), while the distributed beta builds are free to install and use (including for commercial music), non-redistributable, non-modifiable; discloses the opt-in, public bug-reporter diagnostics; README's License section explains the dual arrangement. Governing law is phrased neutrally (Licensor's country of residence + consumer mandatory law) so no jurisdiction string had to be hard-coded; have a lawyer review §8–§11 before the public beta announcement

### Epic 11 — Patch/preset library on drevo (optional)

> [drevo](https://github.com/ice1x/drevo) — an embedded graph DB in Rust (redb),
> cross-platform + WASM. Used **not** for the runtime DSP graph, but as the editor's
> "knowledge store": a catalog of patches, macro-nodes and presets with search and links.
> Enabled behind a feature flag so the core/export don't depend on a DB.
>
> **Integration — embedded crate via the direct Rust API (`src/db.rs`); Bolt/server is
> NOT used.** The drevo core already provides natively: FTS/BM25 (`search_fts_ranked`),
> vector ANN search on HNSW (`build_vector_index`), and auto-embedding (`semantic_register`
> / `set_embedder`) — all in-process, no socket/async runtime, preserving the WASM path
> (`wasm.rs`) and mobile (C-FFI `drevo.h`). Bolt/Cypher are optional frontends over the
> same core, needed only for networked/remote clients
> (ref: drevo [#202](https://github.com/ice1x/drevo/issues/202),
> [#251](https://github.com/ice1x/drevo/issues/251), [#48](https://github.com/ice1x/drevo/issues/48)).

- [x] 000093 — Integration assessment: add `drevo` as a dependency behind the `library` feature flag, CRUD smoke test — new `seclab-library` crate; drevo embedded via its direct Rust API (`redb-backend`, no Bolt), opt-in `--features library`; CRUD + JSON-properties smoke test green 🧪
- [x] 000094 — Storage schema: `Patch` / `MacroNode` / `Preset` nodes, `uses` / `derived-from` / `tagged` edges — typed `Library` layer over drevo (`seclab-library/src/library.rs`) with `kind`/`rel` vocabularies and kind-scoped traversals 🧪
- [x] 000095 — Import a patch (RON) → write metadata and links into drevo (RON stays the source of truth) — `import_patch(ProjectDoc)` stores summary metadata (node/edge counts, kinds, format version) + `tagged` links to `kind:*` facets; `patches_with_node_kind` queries them 🧪
- [x] 000096 — Full-text search over the library (name, tags, description) via drevo's FTS/BM25 — `Library::search` / `search_patches` (BM25, trigram); patch descriptions stored in the FTS-indexed body 🧪
- [x] 000097 — UI: library browser in the editor (list/search/filter by tags, insert a macro-node onto the canvas) — `LibraryBrowser` view-model (`seclab-editor/src/library.rs`: case-insensitive name search + AND tag facets + `all_tags` chips) rendered by `library_browser_ui` (`library_panel.rs`) in the palette's `library` section; clicking an entry calls `import_module_by_name` to drop the saved macro onto the canvas. Items load from `modules_dir` (`refresh_library`) and reload keeps the live filters. Covered end-to-end headlessly: disk→list→filter, import→macro node on canvas (`node_count +1`, `is_macro`, selected), full-frame render with the section 🧪
- [x] 000098 — Store preset banks and "preset → patch" links in drevo — `add_preset_for` (values + `derived-from` link), `create_bank`/`add_to_bank` (`contains`), and `presets_for_patch`/`patch_of_preset`/`presets_in_bank` queries 🧪
- [x] 000099 — 🧩 Verify the `library` layer builds to WASM (shared path with Epic 9)
- [x] 000100 — Library export/backup and drevo schema migrations — `Library::export_json`/`import_json` (idempotent JSON snapshots) + `migrate` (up/down) pass-through 🧪

### Epic 12 — AI assistant (planned from the start)

> A cross-cutting feature: the no-code editor is designed from the outset for the
> human + assistant pair. The foundation (000101–000102) is laid early, in parallel with
> the core. Default models — **Claude (Anthropic)** behind a provider abstraction.
> Principle: **AI proposes — the user applies**; edits go through undoable commands with
> preview, the engine (`seclab-core`) stays the source of truth and validator.
>
> **The assistant's knowledge base = the same embedded drevo** (vector+FTS+auto-embedding,
> direct Rust API `db.rs`), not a separate vector store. Access is hidden behind a
> `KnowledgeStore` abstraction (SOLID/testability); the sole production implementation is
> drevo. Retrieval (000109) is switched on **after** drevo is shaken out in Epic 11.

- [x] 000101 — 🏗️ LLM provider abstraction (`AiProvider` trait), Claude by default, model/key config 🧪
- [x] 000102 — 🏗️ Text/JSON representation of the graph for LLM context (prompt serialization, round-trip) 🧪
- [x] 000103 — NL → patch: generate a graph from a description, mandatory validation of the result via `seclab-core` 🧪
- [x] 000104 — NL edit of an existing graph: the assistant returns a diff, preview before applying 🧪
- [x] 000105 — Apply assistant edits as undoable commands (shared stack with manual editing) 🧪
- [x] 000106 — Suggestions: next node, auto-fix incompatible/dangling connections 🧪
- [x] 000107 — Explain a patch/node in natural language (chat panel / tooltips)
- [x] 000108 — UI: assistant chat panel in the editor (request → proposal → apply/reject) — `assistant_panel_ui` over the `EditSession` view-model, behind the native-only `assistant` feature (keeps the provider stack out of wasm/plugin); **wired into `EditorApp`** (palette "assistant" section): a live `EditSession` seeded from the patch, a provider slot (`set_assistant_provider`), Submit → propose → diff, and Apply pushing the result onto the canvas. The provider call runs on a **background worker thread** (Submit snapshots the doc + spawns `edit_patch`; each frame polls the worker and records the proposal on the main thread via `EditSession::record`), so the blocking transport never freezes the egui frame — a "thinking…" spinner shows while it runs. Real backends are behind the `assistant-net` feature: `set_assistant_anthropic` / `set_assistant_openai` (BYOK key from the OS keychain) and `set_assistant_local` (Ollama); the base `assistant` feature stays HTTP/keychain-free and deterministically tested. The **Settings panel** (`settings_panel_ui` over `AssistantSettings`) is wired into the assistant section — provider/model/sampling, offline/consent, and a masked BYOK-key field over a `KeyStore` (OS keychain under `assistant-net`, in-session otherwise); "apply / connect" (re)builds the live provider the panel selected, and the worker snapshots the panel's config each request 🧪
- [x] 000109 — RAG over the drevo library: example patches/presets as context (ties into Epic 11) — `Library::retrieve_patches` / `retrieve_context` (FTS-ranked patches rendered as a compact prompt block) 🧪
- [x] 000110 — Privacy/security: API key handling, explicit consent before sending the project, offline mode; enforced in the editor's assistant path — a Submit is refused (no worker spawned) while offline or without consent, per `PrivacySettings::blocked_reason` 🧪
- [x] 000111 — 🧩 Offline/local models (optional) via the same `AiProvider` abstraction

#### MVP: "dialogue → your VST/AU" pipeline (see [MVP feature](#-mvp-feature-ai-assistant-that-builds-your-synthplugin-with-you))

- [x] 000112 — BYOK key management: add/remove provider API keys in Settings, stored in the OS keychain (never in project files); framework-free `AssistantSettings` view-model composes provider/model/sampling + privacy (offline/consent) + live key-presence and a `SendBlocker` readiness check (the key value flows straight to the `KeyStore`, never retained), ready for a Settings screen to bind to 🧪
- [x] 000113 — 🧩 `AiProvider` adapter: Anthropic (Claude) reference implementation (chat + structured output) 🧪
- [x] 000114 — 🧩 `AiProvider` adapter: OpenAI-compatible endpoint (covers most third-party providers) — `AssistantSettings` carries a base-URL override (`endpoint`), surfaced as a Settings field for the OpenAI-compatible provider and applied via `OpenAiProvider::with_url`, so it targets local/third-party servers (Ollama's shim, Together, Groq, a self-hosted gateway) rather than only api.openai.com 🧪
- [x] 000115 — Distilled node reference: auto-generate compact "node cards" from the registry (kinds, ports, params) as LLM context 🧪
- [x] 000116 — System pre-prompt & output contract: assistant role, RON `ProjectDoc` schema, refusal rules — versioned prompt assets in-repo 🧪
- [x] 000117 — Skill: "design a synth/effect from a description" (guided questions → draft graph) 🧪
- [x] 000118 — Skill: "explain / repair an existing patch" (uses validator issues as input) 🧪
- [x] 000119 — Critic pass (Occam's razor): review request + draft for redundant nodes/routing, surface trade-offs as short bullets 🧪
- [x] 000120 — Propose→validate→repair loop: every proposal gated by `seclab-core`/`seclab-project` validation, issues fed back to the model until convergence (with retry cap) 🧪
- [x] 000121 — Context compression: structural graph summary + running "session brief" distillation of earlier turns 🧪
- [x] 000122 — 🧩 Token/cost budget guard: estimate and report per-exchange usage, warn before large sends 🧪
- [x] 000123 — "What will be sent?" inspector: show the exact outgoing payload before the first request of a session
- [x] 000124 — Wire the accepted proposal into the editor: apply as undoable diff → audition in the editor (builds on 000104/000105)
- [x] 000125 — End-to-end MVP scenario test: scripted dialogue (mock provider) → validated graph → exported CLAP/VST3 bundle (ties into Epic 7) 🧪
- [x] 000126 — 🧩 Golden-transcript tests for prompt assets: pre-prompt/skills regressions caught by fixture dialogues 🧪

#### Knowledge graph grounding (docs → drevo → GraphRAG / MCP)

- [x] 000127 — Docs→graph pipeline: convert the product documentation (node reference from 000086/000115, port compatibility rules, DSP heuristics, example patches) into a typed drevo knowledge graph — `NodeKind` / `Port` / `Parameter` / `Concept` / `Heuristic` / `ExamplePatch` nodes with `has_port` / `compatible_with` / `in_category` / `explains` / `uses` edges — `Library::build_registry_ontology` derives the structural core (node-kind/port/parameter/category + has_port/has_parameter/in_category/compatible_with) from the registry; `add_concept`/`add_heuristic`/`link_explains` attach authored knowledge 🧪
- [x] 000128 — Assistant retrieval over the graph: `KnowledgeStore` queries fetch only the ontology slice a question needs (FTS + vector + graph traversal), replacing the full node-card corpus in the prompt; measure the token savings per exchange — `Library::knowledge_slice` (FTS → owning node-kinds → compact cards via traversal); test asserts a slice is a fraction of the full `node_reference` corpus 🧪
- [x] 000129 — ~~🧩 Expose the same knowledge graph via drevo's MCP/server mode for external AI agents (dev tooling); off by default, does not change the embedded in-app path~~
  **Won't do (2026-11-24).** Users already get the graph through the in-app assistant (000128); a dev
  agent reads the registry straight from the repo. A server mode would add http/axum deps and an
  untested surface for no user value. If an external agent ever needs it, dump the ontology into an
  existing drevo MCP instead of embedding a server.
- [x] 000130 — 🧩 Keep the graph in sync: regenerate from the registry/docs on release, stale-graph diff check in CI — `Library::missing_ontology_kinds(registry)` diff (empty = in sync); CI test asserts a fresh build covers every registry kind 🧪

### Epic 13 — Factory preset library (clones of real gear)

Recognisable factory patches so a user hears something musical the moment the plugin loads
and has real starting points to tweak — mono synths, polysynths, drum kits, effects. Many
depend on DSP nodes we don't have yet (ladder filter, sub-oscillator, polyphony, spring
reverb, noise, drum voices); those are noted per item and spawn their own 🧩 node subtasks
as each patch is picked up. All of them depend on 000134 (patches must carry parameter
values), so a preset can pin exact knob settings, not just a graph.

- [x] 000134 — 🧩 **Patches carry per-node parameter values** — a preset is structure **and**
  knob settings, not just a graph. Enabler for every factory patch below and for a
  silent-until-note default. `NodeEntry` now carries an optional `values` list (registry
  `params()` order) that round-trips through RON; the plugin's engine builder honours a
  node's stored values unless host automation overrides it, so a preset pins its sound 🧪
- [x] 000135 — **Silent-until-note default patch** — note-gated (`midi-in → adsr → vca.cv`
  with VCA `bias = 0`) so the instrument doesn't drone the instant it loads. The default
  patch is now `oscillator → svf → vca.in` for audio and `midi-in.gate → adsr → vca.cv` for
  control, with the VCA stored biased shut; tests assert silent at rest, audible on a note 🧪
- [x] 000136 — **Moog Minitaur** clone (mono bass): 2 saw/pulse oscillators + sub, ladder
  low-pass, glide. Shipped as `examples/minitaur.ron`: two detuned saws + a square sub an
  octave down (`pitch-osc`), a `glide` (portamento) stage on the pitch, an env-swept
  `ladder`, and a note-gated VCA. Added the `glide` node (control-signal slew over
  `glide_ms`, wrapping the `Smoother`)
- [x] 000137 — **Minimoog Model D** clone: 3 oscillators, ladder filter — the classic
  lead/bass voice. Shipped as `examples/minimoog.ron`: three detuned pitch-tracking
  oscillators (unison / +6 cents / octave-down) → mixer → env-swept `ladder` → note-gated
  VCA. Playable (tracks pitch), silent at rest. Added a `detune_semitones` param to
  `pitch-osc` for the oscillator stack
- [x] 000138 — **Moog Grandmother** clone (semi-modular): 2 oscillators, ladder filter, a
  spring-reverb-style voice. Shipped as `examples/grandmother.ron`: a saw + triangle
  (`pitch-osc`) → env-swept `ladder` → note-gated VCA → `reverb` (Freeverb, generous
  dry/wet for the spring ambience). Built from existing nodes (the `reverb` node stands in
  for the spring)
- [x] 000139 — **Behringer Neutron** clone: 2 oscillators, multimode filter, overdrive,
  delay in the voice. Shipped as `examples/neutron.ron`: two detuned `pitch-osc` → `add` →
  env-swept multimode `vcf` → `waveshaper` (overdrive) → note-gated VCA, with an in-voice
  `fb-delay` mixed back in (dry + wet) so echoes ring past the gate. Built from existing
  nodes
- [x] 000140 — **Korg Minilogue XD** clone: 2 VCO + a digital multi-engine voice, polyphony,
  digital effects. Shipped as `examples/minilogue.ron`: a **4-voice polyphonic** patch —
  four independent voice chains, each fed by a `voice-in` node bound to its own slot (the
  `PolyNoteSource`/`VoiceAllocator` the plugin already drives), summed into a `reverb`
  (digital effect). Each voice is two detuned saw VCOs + a triangle "digital" oscillator →
  env-swept `ladder` → note-gated VCA. (The digital engine is approximated with the
  triangle oscillator; a true wavetable oscillator is left as a future node.)
- [x] 000141 — **Drum-machine kit** patch(es): analog-style kick / snare / hat voices
  (TR-style), triggered per note. Shipped as `examples/drumkit.ron`: kick (pitch-enveloped
  `vco` sine), snare (`noise` + tone), hat (highpassed `noise`), each fired by a `key-gate`
  node on its own MIDI note (36 / 38 / 42). Added the `key-gate` node (+
  `PolyNoteSource::note_gate`) so drums read the polyphonic note source and play together
- [x] 000142 — **Multiband distortion / waveshaper** effect patch (fxpansion Maul-style):
  band-split → per-band drive/waveshape → mix. Shipped as `examples/maul.ron`: a rich saw
  split into three bands by two `svf` crossovers (low = lowpass, mid/high from the cascaded
  highpass), each band driven by its own `waveshaper` (foldback / saturate / hard-clip),
  then recombined. Built from existing nodes (the `svf` lowpass/highpass outputs are the
  crossover)
- [x] 000143 — 🧩 **Ladder-filter node** (`ladder`) — Moog-style four-pole (24 dB/oct)
  resonant low-pass, control-swept like the `vcf`. Zero-delay-feedback TPT design
  (accurately tuned, stable to self-oscillation). Shared prerequisite for 000136/000137;
  demonstrated by the env-swept `examples/ladder_bass.ron` factory patch 🧪
- [x] 000144 — 🧩 **MIDI-pitch-tracking oscillator** (`pitch-osc`) — a generator whose
  frequency follows the played note (`midi-in.pitch_hz → pitch-osc.pitch`), falling back to
  `base_hz` when no note is held. The enabler that makes 000136–000140 *playable* (plain
  `oscillator` is fixed-frequency; `vco` takes an exponential octave CV, not absolute Hz).
  Demonstrated by the playable `examples/mono_lead.ron` (tracks note pitch end-to-end) 🧪
- [x] 000145 — 🧩 **FM operator node** (`fm-op`) — a pitch-tracking sine carrier with a
  phase-modulation (`mod`) input and a harmonic `ratio`/`index`; chaining operators
  (`op → op.mod`) at musical ratios is the basis of FM synthesis (bell/EP/metallic tones) 🧪
- [x] 000146 — 🧩 **Supersaw oscillator node** (`supersaw`) — a pitch-tracking unison stack
  of up to nine PolyBLEP sawtooths, symmetrically detuned and amplitude-normalised, for fat
  trance/EDM leads 🧪
- [x] 000147 — 🧩 **AD (attack–decay) envelope node** (`ad`) — a one-shot envelope that fires
  a full attack→decay contour on each gate edge and ignores the release, for percussion and
  plucks (the second envelope generator alongside `adsr`) 🧪
- [x] 000148 — 🧩 **Envelope follower node** (`env-follower`) — rectifies an audio input and
  smooths it (attack/release ballistics) into a control signal, for auto-wah, dynamic
  tremolo and ducking (audio → CV) 🧪
- [x] 000149 — 🧩 **Sample & hold node** (`sample-hold`) — latches its `in` value on each
  rising edge of a `trig` input and holds it, for stepped-random modulation (noise + clock)
  and clocked LFO staircases 🧪
- [x] 000150 — 🧩 **Slew limiter node** (`slew`) — bounds a control signal's rate of change
  with separate rise/fall times, for portamento, rounded edges and lopsided ramps (a
  generalised, asymmetric `glide`) 🧪
- [x] 000151 — 🧩 **Ring modulator node** (`ring-mod`) — multiplies the input by an internal
  sine carrier (`freq_hz`, dry/wet `mix`), for metallic/clangorous inharmonic tones 🧪
- [x] 000152 — 🧩 **Bitcrusher node** (`bitcrusher`) — lo-fi degradation via bit-depth
  quantisation (`bits`) and sample-rate decimation (`downsample`), with dry/wet `mix` 🧪
- [x] 000153 — 🧩 **Subtract node** (`sub`) — `out = a - b`, the difference counterpart to
  `add` (phase cancellation, mid/side, error signals) 🧪
- [x] 000154 — 🧩 **Rectify node** (`rectify`) — `out = |in|`, full-wave rectifier (octave-up
  fuzz for audio, bipolar→unipolar for control) 🧪
- [x] 000155 — 🧩 **Attenuverter node** (`attenuvert`) — `out = in·scale + offset`, the
  workhorse CV utility (negative scale inverts; offset shifts range) 🧪
- [x] 000156 — 🧩 **Tremolo node** (`tremolo`) — periodic amplitude modulation by an internal
  sine LFO (`rate_hz`, `depth`), the vintage amp shimmer / pulsing pad 🧪
- [x] 000157 — 🧩 **Chorus node** (`chorus`) — a short LFO-modulated delay (`rate_hz`,
  `depth_ms`) mixed with the dry signal, thickening/widening via the moving-tap detune 🧪
- [x] 000158 — 🧩 **Pulse-width oscillator node** (`pwm`) — a pitch-tracking, PolyBLEP
  band-limited pulse with adjustable duty (`width`); 50% = square, narrower = brighter/nasal 🧪
- [x] 000159 — 🧩 **Hard-sync oscillator node** (`hard-sync`) — a slave saw hard-reset each
  master cycle (`sync_ratio`), the aggressive tearing "sync lead"; pitch-tracking 🧪
- [x] 000160 — 🧩 **Showcase example patches** for the new nodes — `examples/supersaw_lead.ron`
  (supersaw → ladder → note-gated VCA), `examples/fm_ep.ron` (2-operator FM electric piano),
  `examples/auto_wah.ron` (saw drone → tremolo → envelope-follower-swept VCF); each wired into
  the `seclab-plugin` examples manifest with a targeted engine test 🧪
- [x] 000161 — 🧩 **AudioUnit validation gate** — `cargo xtask validate-au` reads the built
  `.component`'s codes and runs Apple's `auval` (authoritative AU check: format negotiation,
  render at all sample rates, params, MIDI); a non-blocking CI `au validate` job builds the
  AUv2 and runs it, so the VST3/AU export is proven, not just the CLAP (`auval_args` unit-tested) 🧪
- [x] 000166 — **Behringer Edge** clone (analog percussion): a mono percussion voice — the
  second Behringer requested alongside Neutron (000139). Shipped as `examples/edge.ron`: a
  pitch-tracking tone + `noise` → resonant `ladder` → note-gated `vca`, the amp driven by a
  one-shot `ad` envelope so a note fires a short **hit that decays** (kick/tom/zap), unlike a
  sustained lead/bass. Built from existing nodes; wired into the examples manifest with a
  `edge_is_a_percussive_hit_that_decays` test ([#208](https://github.com/ice1x/SecLab/issues/208)) 🧪
- [x] 000168 — **Roland TB-303** clone (acid bass): the classic squelchy mono-bass. Shipped as
  `examples/tb303.ron` and offered in the editor's factory-patch list: a single saw (`pitch-osc`)
  with `glide` (the 303 **slide**) → a **high-resonance** `ladder` swept by a filter `ad`
  env-mod (the "wow"/squelch) → note-gated `vca` with its own short amp `ad` (a plucky, decaying
  note). Built from existing nodes; a `tb303_is_silent_at_rest_squelches_on_a_note_and_decays`
  test asserts the silent→squelch→decay behaviour ([#219](https://github.com/ice1x/SecLab/issues/219)) 🧪
- [x] 000169 — **Roland SH-101** clone (mono synth): the versatile saw/pulse/sub mono-synth.
  Shipped as `examples/sh101.ron` and in the factory-patch list: saw (`pitch-osc`) + pulse
  (`pwm`) + square sub + a hint of `noise`, leveled (`attenuvert`) and summed → resonant
  `ladder` → note-gated `vca`, with **one ADSR fanned out** to both the filter cutoff and the
  amp (the SH-101 has a single envelope) and `glide` for portamento. Built from existing nodes;
  a `sh101_is_silent_at_rest_and_sustains_a_note` test asserts silent→sustained (distinct from
  the plucky 303/Edge) ([#221](https://github.com/ice1x/SecLab/issues/221)) 🧪
- [x] 000170 — **Roland Juno-60** clone (polysynth): the lush chorus polysynth. Shipped as
  `examples/juno60.ron` and in the factory-patch list: a **4-voice polyphonic** pad (each
  `voice-in` voice a saw + pulse (`pwm`) + square sub DCO → resonant `ladder` → note-gated
  `vca`, one `adsr` to filter+amp), the four voices summed into the signature **`chorus`**.
  Uses the same `PolyNoteSource`/voice-allocator the plugin drives (as the Minilogue clone
  does). A `juno60_is_silent_at_rest_and_polyphonic_notes_sound_through_the_chorus` test plays
  a chord into the poly source ([#223](https://github.com/ice1x/SecLab/issues/223)) 🧪
- [x] 000171 — 🧩 **Wavetable oscillator node** (`wavetable`) — a pitch-tracking oscillator that
  **morphs** across a built-in four-frame bank (sine → triangle → saw → square, each synthesised
  additively so it is band-limited by construction). The `position` (a parameter **summed** with
  a `position` CV input, so an envelope/LFO can sweep the timbre) blends between frames with
  linear phase+frame interpolation. Closes the "future wavetable oscillator" gap noted for the
  Minilogue's digital engine; unit-tested for audible/finite output, pitch tracking, and that
  higher `position` (and CV) adds harmonics ([#225](https://github.com/ice1x/SecLab/issues/225)) 🧪
- [x] 000203 — 🧩 **Wavetable Pad factory patch** (`examples/wavetable_pad.ron`) — the first
  instrument to actually **play** the `wavetable` node (000171 shipped the node with only unit
  tests, no patch used it): two wavetable oscillators (one up-detuned ~10 cents via a
  control-rate pitch scale) mixed into a gentle ladder low-pass and a note-gated VCA with a
  **slow pad envelope**, a slow LFO sweeping the **`position` morph** (the wavetable's signature
  movement), then chorus + reverb. A **digital** timbre among the analog clones; silent-until-
  note, loadable from the editor's factory palette as "Wavetable Pad". Behavioural test asserts
  two wavetable nodes, silence at rest, and a bloom once the slow envelope opens 🧪
- [x] 000204 — 🧩 **Three showcase patches for previously-undemoed nodes** — an audit (`grep -rl
  'kind: "<k>"' examples/`) found several expressive DSP nodes that no patch actually played, so
  they were invisible in the factory palette. Added one patch each: **Plucked String**
  (`examples/pluck_string.ron`, the `karplus` physical model, gated per note → reverb), **Sync
  Lead** (`examples/sync_lead.ron`, a `hard-sync` oscillator through an envelope-swept `ladder`),
  and **Vowel Pad** (`examples/vowel_pad.ron`, a saw through the `formant` filter whose vowel a
  slow LFO morphs a→e→i→o→u). All note-gated / silent-until-note, in the example manifest and the
  factory palette, each with a behavioural test (contains the target node, silent at rest, sounds
  on a note) 🧪
- [x] 000205 — 🧩 **Three more showcase patches for undemoed nodes** — continuing the 000204
  audit: **Granular Cloud** (`examples/granular_cloud.ron`, a saw granulated by `granular` with a
  slow LFO scanning the grain position; short read-back so it blooms promptly), **West-Coast
  Fold** (`examples/west_coast_fold.ron`, a triangle through `wavefolder` → gentle `ladder`), and
  **Ring Bell** (`examples/ring_bell.ron`, a sine `ring-mod`-ulated by a fixed 200 Hz carrier for
  inharmonic bell partials, plucky decay). All note-gated, in the example manifest + factory
  palette, each with a behavioural test (contains the target node, silent at rest, sounds on a
  note) 🧪
- [x] 000206 — 🧩 **Three more showcase patches — resonator, bitcrusher, sample-hold** —
  completing the undemoed-node audit: **Struck Resonator** (`examples/resonator_pluck.ron`, a
  short noise burst — gated by a fast `ad` — excites a pitched `resonator` that rings),
  **Lo-Fi Crush** (`examples/lofi_crush.ron`, a saw through the `bitcrusher` at 4-bit / ÷8),
  and **Random Steps** (`examples/random_steps.ron`, a `clock` sampling a fast free-running LFO
  through `sample-hold` into a stepped, pseudo-random `ladder` cutoff — the classic sci-fi
  burble). All note-gated, in the example manifest + factory palette, each with a behavioural
  test 🧪
- [x] 000220 — 🛠️ **Extract a shared STFT overlap-add engine (`seclab_nodes::stft`)** — `pitch-shifter`
  and `spectral-freeze` each inlined the same short-time-Fourier scaffolding (Hann analysis FIFO,
  per-hop forward FFT, inverse FFT + constant-overlap-add, FIFO/accumulator shifts, latency-matched
  dry delay), differing only in the spectral transform between analysis and synthesis. That now
  lives once in an `Stft` engine (`dry_delay`/`push`/`forward`/`synthesize`/`reset` + the shared
  constants and Hann² COLA norm); each node keeps only its `transform` over `self.stft.fft_work`.
  Mirrors the 000215 biquad-core extraction. Pure refactor — no API/registry/param/`docs/nodes.md`
  change, every per-node DSP test passes unchanged, engine has its own identity-round-trip test.
  Future spectral nodes now cost only their transform 🧪
- [x] 000249 — 🧹 **Scrub the previous project name from `CHANGELOG.md` and `docs/backlog.md`** — after
  the history was squashed for the public launch, the rename-documenting entries (000243 / 000245 /
  000246) still spelled out the old brand and its crate-prefix initials — the only place the name
  survived. Rewrote those entries in neutral wording (what each rename produced, not what it replaced)
  so a full case-insensitive audit of the tree finds zero occurrences of the previous name in any
  variant. Docs-only
- [x] 000248 — 📝 **Slim the README; move the plan and design out of it** — the README had grown to
  ~1130 lines, dominated by the full task backlog plus a long design essay. Moved the roadmap + task
  checklist here to [`backlog.md`](backlog.md) and the goals / stack & key decisions / principles /
  AI-assistant design to [`overview.md`](overview.md); the README is now a ~45-line landing page (what
  it is, quick start, documentation links, license). Nothing lost — content moved verbatim. Source
  comments that cited "the README's design pillars / MVP scenario" now point at `docs/overview.md`. The
  CHANGELOG remains its own file. Docs-only reorg
- [x] 000247 — 📄 **Relicense Apache-2.0 → PolyForm Strict 1.0.0** — ahead of going public, swap the
  placeholder Apache license for PolyForm Strict (source-available, not open-source: read-only, no
  use/modify/redistribute/commercialize). `LICENSE` holds the verbatim PolyForm text + licensor
  copyright; new `NOTICE` covers third-party (permissive) deps and the CLAP/VST3-SDK format terms;
  `Cargo.toml` `license` → `LicenseRef-PolyForm-Strict-1.0.0`. Dependency-license audit confirmed no
  GPL/AGPL mines, so the strict license is compatible 🧪
- [x] 000246 — 🧹 **Finish the rebrand in the `web/` demos** — the HTML/JS of the browser demos were
  missed by the earlier sweeps, leaving the previous name in page titles/`<h1>` and launcher comments,
  and a worklet file whose name still carried the old brand's initials. Renamed it to
  `seclab-processor.js` (fixing the `fetch` and README refs) and swapped the remaining strings to
  `SecLab` in the web HTML/JS. Final audit: no trace of the previous name anywhere in the tree 🧪
- [x] 000245 — 🏷️ **Rename the internal crates to the `seclab-*` prefix** — the previous prefix was
  the old brand's initials, keeping the dropped name in every crate. All ten crates renamed
  (`seclab-core`, … `seclab-ai`/`seclab-library`/`seclab-plugin`): directories, package names,
  workspace members/deps, inter-crate deps, Rust paths (`seclab_core`), the cdylib (`libseclab_plugin`),
  CI/release commands, and the bundle filenames (`seclab-plugin.{clap,vst3,component,app}`). `xtask`
  keeps its name. Mechanical, no behaviour change; all builds/tests/clippy/fmt pass 🧪
- [x] 000244 — 🔧 **Adapt `seclab-library` to the drevo 0.2.0 `Properties` API** — the sibling `drevo`
  checkout bumped `drevo-core` 0.1.1 → 0.2.0, reshaping `Properties` from a `HashMap` tuple-struct
  into an opaque sorted map (no `Properties(map)` ctor, no `.0`). Migrated the five construction sites
  to `Properties::from(map)` and the read sites to `.get(key)` / `props[key]` (now `Index<&str>`),
  in `src/` and the integration tests. Keeps the non-blocking `library / drevo` job green; no other
  crate affected (drevo is behind the opt-in `library` feature) 🧪
- [x] 000243 — 🏷️ **Rename the project to `SecLab`** — dropped "VST" (Steinberg trademark) for
  **SecLab** (the author's own music project since 2014). Repo renamed to `ice1x/SecLab`; swept across
  app/window title, in-editor version label, plugin `NAME`/`CLAP_ID` (`com.ice1x.seclab`), the plugin
  structs (now `SecLab`/`SecLabParams`), all docs/README/links, crate descriptions, the `docs/nodes.md`
  header, and the CI artifact name. Keychain service and the modules/settings dir moved with the brand
  (safe pre-release). The internal crate names and the CLAP bundle filename (`seclab-plugin.clap`) were
  left unchanged, so the clap-validator gate is unaffected 🧪
- [x] 000242 — 🔐 **The Submit gate defers to `send_blocker`, closing a key-check divergence** —
  the editor's Submit handler enforced privacy (000110) + blank model (000237) but **skipped the key
  check**, assuming "provider configured → key present". Wrong: a cloud `OpenAiProvider` holds a
  key-store handle and reads the key live at request time, so the Settings line could show *"no API
  key"* while Submit spawned a worker that then 401'd. Submit now calls `send_blocker` (the single
  source of truth the readiness line uses) and refuses up front. **Behavior change:** a key-requiring
  provider with no key is now refused before sending (was: try + fail). New editor test; flow/privacy
  tests stub an in-memory key to stay sendable 🧪
- [x] 000241 — 🔌 **Each provider remembers its own endpoint** — completes 000238 (model) for the
  other provider-specific field. The endpoint override was one shared value `select_provider` never
  touched, so a custom local URL (`http://localhost:1234/…`) carried into the OpenAI-compatible
  provider silently pointed the cloud call at localhost. `AssistantSettings` now keeps a per-provider
  endpoint memory (`RememberedEndpoints`, mirroring `RememberedModels`): `select_provider` saves the
  outgoing override and restores the incoming provider's own (`None` → provider default), `set_endpoint`
  records it against the current provider. Persists in `settings.ron` (`#[serde(default)]`, omitted
  while empty), older files load unchanged. Unit-tested in seclab-ai 🧪
- [x] 000240 — 🔢 **The generation token budget is floored at 1** — `max_tokens` is cloned verbatim
  into both senders' request bodies (`"max_tokens": …`) and both APIs reject `0` (must be positive),
  yet the Settings panel's bare `DragValue` has no floor, so dragging to zero read "ready ✓" then
  failed server-side — the same ready-but-fails trap as 000237–000239, for sampling. `set_max_tokens`
  now floors at 1 (mirroring `set_temperature`'s clamp); only the lower bound is clamped since the
  upper is model-dependent. Unit-tested in seclab-ai 🧪
- [x] 000239 — ✂️ **The model identifier is trimmed before it is stored and sent** — a model id is
  cloned verbatim into the request body (`"model": …`), yet `set_model` kept it raw while readiness
  only trimmed to test for *emptiness*, so a pasted `"qwen2.5-coder:14b "` (stray trailing space) read
  "ready ✓" and then failed server-side with *model not found* — the same ready-but-fails trap as a
  blank (000237) or mismatched (000238) model. `AssistantSettings::set_model` now trims its input (into
  both the live config and the per-provider memory), as `store_key`/`set_endpoint` already do, and
  `with` trims a model restored from an older `settings.ron`; a whitespace-only value collapses to
  empty → "no model selected". Unit-tested in seclab-ai 🧪
- [x] 000238 — 🎛️ **Each provider remembers its own model** — provider model ids are not
  interchangeable (a `claude-…` id means nothing to Ollama), but selecting a new provider used to
  leave the old model behind, so a keyless local server read "ready ✓" and then failed server-side
  with *model not found*. `AssistantSettings` now keeps a per-provider model memory: `select_provider`
  saves the outgoing model and restores the incoming provider's own (blank → "no model selected", per
  000237); `set_model` records it against the current provider. Switching back and forth returns to
  each provider's own model; persisted in `settings.ron` (field `#[serde(default)]`, omitted while
  all-blank, so older files load unchanged). Unit-tested in seclab-ai and the editor 🧪
- [x] 000237 — 🚦 **Readiness flags a missing model and the send refuses one** — the keyless local
  provider needs no key, so once online and consented the only remaining gate is a chosen model; a
  blank model id otherwise sails through to a confusing server-side rejection. `seclab_ai::SendBlocker`
  gains `NoModel`, `AssistantSettings::send_blocker` returns it (after the privacy/key gates) for a
  blank model, so the Settings readiness line reads *"not ready: no model selected"*; the editor's
  Submit handler mirrors it with *"cannot send: no model selected"*, spawning no worker. Pure
  view-model logic, unit-tested in seclab-ai and at the editor layer (send guard + the panel branch) 🧪
- [x] 000236 — 🧲 **Settings offers the local server's models as one-click picks** — building on
  000235, the assistant Settings panel gains a **"↻ fetch"** button for the local provider that
  queries the configured server (blank → Ollama) and lists its installed models as selectable chips,
  so the user picks `qwen2.5-coder:14b` with a click instead of typing it. New
  `SettingsAction::FetchModels` → `EditorApp::fetch_assistant_models` (keyless `LocalProvider`, under
  `assistant-net`); the fetched list lives on `AssistantHost::models`. Panel branches tested headless;
  the live fetch follows the gated-but-untested network pattern 🧪
- [x] 000235 — 📋 **The local provider can list its installed models** — `seclab_ai::LocalProvider::list_models`
  queries the local server's `GET /v1/models` (every OpenAI-compatible server exposes it beside
  `/chat/completions`) and returns the installed model ids, so a UI can offer them as a picklist
  instead of making the user type `qwen2.5-coder:14b`. New pure helpers `openai::models_url` (derives
  the listing URL) and `openai::parse_models_list` (`data[].id`); the `HttpTransport` seam gains a
  `get` (real socket only behind `net`). Keyless by default; whole path unit-tested offline via
  `MockTransport`. No Settings-panel wiring yet — a model picklist is the follow-up 🧪
- [x] 000234 — 🎚️ **Local-server endpoint presets + provider-aware model hints in Settings** — with the
  local provider selected, one-click preset buttons (Ollama / LM Studio / llama.cpp) fill the endpoint
  with each backend's default URL, from a new `seclab_ai::LocalBackend::ALL`; no more remembering
  `localhost:11434/v1/chat/completions`. The model placeholder adapts per provider (`e.g.
  qwen2.5-coder:14b` for local). Pure UI/view-model, offline tests 🧪
- [x] 000233 — 💬 **The AI assistant is live in the standalone app (chat + Settings, persisted)** — the
  NL→patch assistant, the Settings view-model, `settings.ron` persistence and the local keyless
  provider all existed behind the `assistant` feature, which no shipping binary enabled, so the panels
  were unreachable outside tests. `seclab-standalone` now builds `seclab-editor` with `assistant-net`: the chat
  and provider/model/endpoint/privacy Settings panels render in the real app with the live network
  providers and the OS keychain. `EditorApp::load_assistant_settings` restores the saved choices from
  `settings.ron` at startup, and "apply / connect" saves them (never the key). So: open the app, pick
  provider **local** + `qwen2.5-coder:14b`, consent, chat to Ollama with no key — remembered next
  launch. The plugin keeps the editor assistant-less for now. Offline test 🧪
- [x] 000232 — 🖥️ **Local, keyless LLM provider selectable in Settings (Ollama / LM Studio / llama.cpp)** —
  the keyless `LocalProvider` (000111) that talks the OpenAI-compatible protocol to a `localhost`
  server existed but was unreachable from the UI: `ProviderKind` had only `Anthropic` and
  `OpenAiCompatible`, and the cloud adapter *requires* a BYOK key, so running
  `ollama run qwen2.5-coder:14b` meant storing a throwaway key to pass the readiness gate. Adds a
  first-class `ProviderKind::Local` — listed in `providers()`, marked keyless via `requires_key()`,
  and skipped by the `send_blocker` key check (offline/consent still apply). The Settings panel shows
  the endpoint field (blank → Ollama's `localhost:11434`) and hides the key controls; the editor
  routes `Local` to a new `set_assistant_local_endpoint` wiring `LocalProvider::at(url)` with no
  keychain read. Cloud providers unchanged. Offline tests 🧪
- [x] 000231 — ⚙️ **Assistant settings persist to `settings.ron` — keys stay in the keychain** — the
  Settings view-model (provider, model, token budget, temperature, endpoint override, offline/consent
  policy) was in-memory only, so every restart reset the provider/model choice. A new `seclab_ai::persist`
  module reads/writes those choices as RON: `save_settings(dir, &settings)` / `load_settings(dir)`, where
  a missing file is the normal first-run default and a corrupt file errors rather than silently resetting.
  The directory is the caller's (the apps pass `user_modules_dir()`), keeping `seclab-ai` free of
  platform-path logic and of a `seclab-editor` dependency. **No key is ever written** — `AssistantSettings`
  holds none (it reads presence from the `KeyStore`; the secret stays in the OS keychain), and a test
  saves with a key configured then asserts the on-disk bytes never contain it. Pure filesystem + RON, no
  network 🧪
- [x] 000230 — 🎛️ **Edits preserve the authored panel + a hard coherence gate** — prompt v2 (000229)
  let the assistant author a panel but left two gaps. `ProjectDoc::to_prompt` (the current patch shown
  to the model on an edit) emitted only structure, so an edit silently dropped every authored
  `values`/`widgets`/`panel_pos`/`panel_color`/`panel_hidden`; the node-line grammar (prompt header →
  **v2**) now carries each as an optional non-default-only token and `from_prompt` parses them back, so
  the panel round-trips exactly while structure-only patches stay terse. And the mandatory validator
  (`patch_issues`) now runs a **panel-coherence** gate: widget labels must be known, `widgets`/`values`
  must not outnumber the kind's parameters, every value must sit inside its registry `min..max`, hidden
  indices must exist, and `panel_color` must be `#rrggbb` — an incoherent panel is fed back for repair.
  The valid-label set lives once as `seclab_project::VALID_WIDGET_LABELS` (a `seclab-editor` test pins its
  `WidgetKind` enum to the same set). Fully offline tests 🧪
- [x] 000229 — 🤖 **The assistant authors the control panel, not just the graph** (prompt v2) — the
  NL→patch contract was structure-only (kinds/ports/edges), so a generated patch arrived as a bare
  graph with an auto-gridded default panel the model never chose. `NodeEntry` already carried the
  interface (`values`/`widgets`/`panel_pos`/`panel_color`/`panel_hidden`, optional via serde) and
  `from_ron` already accepted it — only the contract was silent. `seclab-ai`'s prompt is now `system_v2.md`
  (`PROMPT_VERSION` → 2) with a **"Designing the interface"** section documenting each field and the
  five valid widget labels (`knob`/`slider`/`fader`/`switch`/`xy-pad`); the embedded example is
  enriched to demonstrate them and regenerated from the graph API; the generate/edit pipeline passes
  the authored interface through untouched. Fully offline tests (preamble documents every field +
  label, example carries valid panel data, a scripted reply's values/widgets/panel survive
  `generate_patch`). Follow-ups: round-trip existing values/panel through `to_prompt` so edits keep
  the interface; validate panel coherence as a hard gate 🧪
- [x] 000228 — 🎛️ **Poly Ensemble patch** (`examples/poly_ensemble.ron`) — the full eight-voice
  showcase. Juno-60 and Minilogue XD each bind only four of the allocator's eight voice slots; this
  patch binds all `MAX_VOICES` (8): eight independent `voice-in` chains (saw `pitch-osc` → ADSR-gated
  `vca`, bias 0 → silent at rest) summed through a balanced `add` tree into a master `phaser` for a
  string-ensemble swirl (distinct from Juno's chorus / Minilogue's reverb). An eight-note chord lights
  up every slot — proof the allocator and per-voice fan-out scale to the whole bank. Graph-API
  generated, in the manifest + factory palette ("Poly Ensemble"), with an eight-`voice-in` /
  silent-at-rest / single-note / eight-note-chord-sums-and-stays-bounded test 🧪
- [x] 000227 — 🎛️ **Korg MS-20 clone patch** (`examples/ms20.ron`) — a factory clone whose signature
  (unlike any existing clone) is **two filters in series**: VCO1 + VCO2 → mixer → HPF → LPF → VCA
  (confirmed from Korg's own spec/signal flow). Two `pitch-osc` VCOs (saw + detuned square) summed by
  `add`, into two `vcf` filters (both 2-pole/12 dB-oct like the hardware) wired HP → LP, the LPF given
  a high peak + wide envelope sweep for the aggressive resonant MS-20 bite. One ADSR (EG2) sweeps both
  filters and gates the `vca` (bias 0 → silent at rest), matching the MS-20's EG2 wiring. Graph-API
  generated, in the manifest + factory palette, with a two-filters-in-series / silent-at-rest /
  audible-on-note test 🧪
- [x] 000226 — 🎛️ **Vocoder Choir showcase patch** (`examples/vocoder_choir.ron`) — demos the
  `vocoder` (000218) as a playable instrument. Carrier = a 7-voice `supersaw` tracking the note;
  modulator = white `noise` shaped by the `formant` filter into a vowel; the vocoder imprints the
  vowel's formants onto the supersaw, and an ADSR-gated `vca` (bias 0) keeps it silent at rest.
  Playing a note sings a bright, vowel-tinted choir. Generated from the graph API, in the manifest +
  factory palette, with a silent-at-rest / audible-on-note test 🧪
- [x] 000225 — 🎛️ **Spectral Bloom showcase patch** (`examples/spectral_bloom.ron`) — the first
  factory patch on the spectral family, making `spectral-blur` (000224) audible: a saw `pitch-osc`
  through an ADSR-gated `vca` into `spectral-blur` at a high `amount`. A held note is a saw with a
  smeared attack; on release the blurred spectrum blooms into a soft, reverb-like tail. Generated from
  the graph API, in the example manifest + factory palette, with a silent-at-rest / audible-on-note
  behaviour test (32 × 256 frames to clear the STFT latency) 🧪
- [x] 000224 — 🧩 **Spectral blur node** (`spectral-blur`) — a one-pole temporal smoothing of the
  magnitude spectrum (blurring the spectrogram along the time axis). Each frame every bin's magnitude
  is low-passed across frames (`M' = amount·M' + (1-amount)·|X|`) while the phase vocoder propagates
  the pitch, so `amount = 0` is a faithful round-trip and `amount → 1` smears transients and blooms a
  note into a long, clean decaying tail after the input stops — a reverb-like "spectral smear". Tails
  stay clean because each bin holds its last audible phase advance through silence instead of rotating
  on numerical noise. Fourth node on the shared `seclab_nodes::stft` engine (000220), reusing the
  `spectral-freeze` phase-vocoder structure with continuous smoothing instead of a hard freeze. Params
  `amount` (0..0.999) / `mix`, `effect` category, `latency_frames`, live `set_params`. Unit-tested
  (no-blur reconstructs; a burst→silence leaves a 440 Hz tail that grows with `amount`; silence/dry/
  bounded) + registry test. `docs/nodes.md` regenerated 🧪
- [x] 000223 — 🧩 **Whisperize node** (`whisperize`) — the phase-vocoder "whisper voice", complement
  of `robotize`: each frame keeps its magnitude spectrum but draws a fresh **random** phase per bin.
  Destroying phase coherence removes all pitch, but the preserved magnitude envelope keeps the timbre
  — a sung vowel becomes the same vowel whispered. DAFX (Zölzer) `ft = abs(f)·exp(i·rand)`; the phase
  comes from a seeded xorshift32 PRNG (same seed as `noise`) so renders are deterministic and `reset`
  replays. Third node on the shared `seclab_nodes::stft` engine (000220), memoryless per frame but for the
  PRNG. Single `mix` param, `effect` category, `latency_frames`, live `set_params`. Unit-tested on the
  law (a 440 Hz tone's tonality ≈1 collapses to ≈0.0005 while energy stays in-band) + determinism +
  silence/dry/bounded + registry test. `docs/nodes.md` regenerated 🧪
- [x] 000222 — 🧩 **Robotize node** (`robotize`) — the phase-vocoder "robot voice": each frame keeps
  its magnitude spectrum and discards the phase, so every resynthesised grain is identical and the
  overlap-add becomes a pulse train one hop apart. The output pitch collapses to `sample_rate /
  STEP_SIZE` (≈187.5 Hz at 48 kHz) and its harmonics **regardless of input pitch**, while the timbre
  (magnitude envelope) is preserved — a monotone, buzzy robot. DAFX (Zölzer) `r = abs(f)`; the
  reference `fftshift` that centres the zero-phase pulse is folded into the frequency domain as the
  `(-1)^k` half-frame shift. Second node on the shared `seclab_nodes::stft` engine (000220), memoryless
  per frame like `spectral-gate`. Single `mix` param, `effect` category, `latency_frames`, live
  `set_params`. Unit-tested on the DSP law (output autocorrelation at lag `STEP_SIZE` ≈1 while the dry
  tone is not; a different input pitch gives the same hop period) + silence/dry/bounded + registry
  test. `docs/nodes.md` regenerated 🧪
- [x] 000221 — 🧩 **Spectral gate node** (`spectral-gate`) — a frequency-domain noise gate: the
  gate decision is made **per bin**, not on the whole signal. Each frame keeps only the bins within
  `threshold_db` of that frame's loudest bin and zeroes the rest, so a tone over a hiss floor comes
  out clean and, pushed harder, a sound is stripped to its strongest partials (threshold is
  peak-relative, so it tracks level). First node on the shared `seclab_nodes::stft` engine (000220) —
  the whole thing is one ~15-line transform, no phase state, proving the refactor's payoff. Params
  `threshold_db` (−120..0) / `mix`, `effect` category, `latency_frames`, live `set_params`.
  Unit-tested (near-open reconstructs, −40 dB partial gated at −30 dB and returns at −50 dB, dry mix,
  bounded) + registry test. `docs/nodes.md` regenerated 🧪
- [x] 000219 — 🧩 **Spectral freeze node** (`spectral-freeze`) — captures the current short-time
  spectrum and sustains it indefinitely (an instant of sound → endless pad). `freeze` control low =
  faithful STFT resynthesis of the input; `freeze` high = holds the last magnitude spectrum and
  keeps advancing each bin's phase, so the drone rings on through silence and ignores later input.
  Same STFT overlap-add engine as the pitch shifter on the shared `seclab_nodes::fft`; unfrozen the
  synthesis phase telescopes back to the true phase (reconstruction), frozen it rotates the held
  magnitudes at their captured pitch. Input 0 audio + input 1 `freeze` control, param `mix`,
  `effect` category, `latency_frames`, live `set_params`. Unit-tested: faithful unfrozen
  reconstruction, sustain-through-silence, freeze-ignores-later-input, dry mix, bounded + a registry
  test driving the control. `docs/nodes.md` regenerated 🧪
- [x] 000218 — 🧩 **Channel vocoder node** (`vocoder`) — the classic "robot voice": a two-input
  effect imprinting the spectral envelope of a **modulator** (voice) onto a **carrier** (synth).
  Modulator → band-pass bank → per-band envelope followers; carrier → same bank, each band gated by
  its modulator envelope, summed. 16 log-spaced constant-Q bands (80 Hz–7 kHz; Moog-16 band count,
  log spacing per MFOS), each an RBJ band-pass on the shared `seclab_nodes::biquad` core (reuses the
  000215 refactor), per-band Q derived from the spacing so bands tile. Params `release_ms` / `mix`,
  `effect` category, live `set_params`. A processing utility (two audio ins) → no factory patch,
  like the EQ nodes. Unit-tested for the vocoder law (flat carrier takes the modulator's band, and
  it tracks when the band moves), silence gating from either input, verbatim dry mix, bounded
  output + a two-input registry test. Primary sources: Wikipedia, Moog 16-ch, MFOS 12-ch;
  `docs/nodes.md` regenerated 🧪
- [x] 000217 — 🧩 **Showcase patch for the pitch shifter — Octave Stack** — makes the new node
  playable from the palette: **Octave Stack** (`examples/octave_stack.ron`) is a 220 Hz saw through
  `pitch-shifter` at +12 semitones, 50 % dry/wet, so the fundamental and its octave ring together
  for a thick lead. The shifter's own `mix` supplies the octave layer in one node (no splitter) and
  its latency-matched dry path keeps the layers aligned. In the example manifest + factory palette,
  with a silent-at-rest / audible-on-note test (on-note window widened past the STFT latency) 🧪
- [x] 000216 — 🧩 **Phase-vocoder pitch shifter node** (`pitch-shifter`) — transposes up/down
  **without** changing speed (complement to `freq-shifter`: multiplies every partial's frequency by
  a ratio, so harmonics stay integer and the tone keeps character an octave away). Bernsee's
  canonical STFT `smbPitchShift`: Hann-windowed overlapping frames → FFT → per-bin true frequency
  from the inter-frame phase advance → magnitudes/frequencies moved to ratio-scaled bins → phase
  re-accumulated → inverse FFT + overlap-add (bins past Nyquist dropped = frequency-domain
  anti-aliasing). Params `semitones` (±12) / `mix` (dry path latency-matched), `effect` category,
  reports `latency_frames`, live `set_params`. Ships a self-contained in-place radix-2 FFT
  (`seclab_nodes::fft`) — no FFT dependency — verified against a naïve DFT. Primary source: Bernsee,
  "Pitch Shifting Using the Fourier Transform" + `smbPitchShift.cpp`. Unit-tested for unit-gain
  reconstruction, octave up/down, dry-mix pitch preservation; `docs/nodes.md` regenerated 🧪
- [x] 000215 — 🛠️ **Extract a shared Direct Form I biquad core (`seclab_nodes::biquad`)** — the four
  RBJ cookbook nodes (`filter`/`Biquad`, `shelf-eq`, `peak-eq`, `allpass`) each inlined the same
  normalised-`Coeffs` struct, the `x1/x2/y1/y2` delay state, the per-sample difference equation and
  `reset`. That duplicated arithmetic now lives once in `BiquadCoeffs::normalized` (the one `/a0`)
  and `BiquadState::step`/`reset`; each node keeps only its own coefficient formula. Pure internal
  refactor — no API, registry, param or `docs/nodes.md` change, and every node's existing DSP-law
  test still passes. The core has its own tests incl. a bit-identical check against a hand-rolled
  Direct Form I recurrence 🧪
- [x] 000208 — 🛠️ **Library owns the unique patch title (drevo #595 drift)** — drevo stopped
  enforcing unique titles (`create_node` now accepts a repeat), reddening the non-required
  `library / drevo` CI job on `a_duplicate_title_is_rejected`. `import_patch` now guards the
  library key itself: it checks `get_node_by_title` before writing and refuses a taken title with
  `DrevoError::DuplicateTitle`. Adapted to the actual drevo API (no pinning an old checkout) 🧪
- [x] 000214 — 🧩 **Showcase patches for the new effect nodes** — the two most demonstrable nodes
  from this cycle as note-gated factory instruments: **Flanged Sweep** (`examples/flanged_sweep.ron`,
  a saw through the self-sweeping `flanger`) and **Metallic Shift** (`examples/metallic_shift.ron`,
  a saw through the `freq-shifter` at +250 Hz for an inharmonic bell). In the example manifest +
  factory palette, each with a silent-at-rest / audible-on-note behavioural test 🧪
- [x] 000213 — 🧩 **Frequency shifter node** (`freq-shifter`) — single-sideband (Bode) shift of
  the whole spectrum by a fixed `shift_hz` (inharmonic; distinct from pitch-shift and ring-mod).
  Analytic signal via an FIR Hilbert transformer (ideal `2/(πn)`, Blackman-windowed, 65 taps),
  complex rotation, real part; dry path latency-matched. Primary sources: Scilab `hilb`,
  Reilly/Frazer/Boashash 1994. Params `shift_hz`/`mix`, `effect` category, `docs/nodes.md`
  regenerated. Unit-tested incl. single-sideband mirror suppression 🧪
- [x] 000212 — 🧩 **Allpass filter node** (`allpass`) — unity magnitude at every frequency, only
  the phase is shaped: the building block of phasers, Schroeder reverbs and fractional-delay
  effects, now first-class (the `phaser` used allpass sections internally). RBJ Audio EQ Cookbook
  APF biquad (primary source), Direct Form I; magnitude exactly unity, −180° phase at the centre
  (a settled centre tone comes out inverted). Params `freq_hz`/`q`, `filter` category,
  `docs/nodes.md` regenerated. Unit-tested against the flat-magnitude + phase-inversion laws 🧪
- [x] 000211 — 🧩 **Peaking (bell) EQ node** (`peak-eq`) — a resonant boost/cut of one band around
  a centre frequency, the parametric mid completing a basic EQ with the low/high `shelf-eq`.
  Distinct from `biquad`'s notch (band removal). RBJ Audio EQ Cookbook peakingEQ coefficients
  (primary source), Direct Form I; exact passthrough at 0 dB, DC/Nyquist stay unity, centre gain
  exactly `A² = 10^(dB/20)`. Params `freq_hz`/`q`/`gain_db`, `filter` category, `docs/nodes.md`
  regenerated. Unit-tested against the gain law 🧪
- [x] 000210 — 🧩 **Downward expander node** (`expander`) — the mirror of `compressor`: pushes
  quiet parts quieter (widening dynamic range), but smoothly by `ratio` rather than `gate`'s hard
  cutoff, with a `range_db` floor so it never fully mutes. Static curve `output = T + R·(x−T)`
  below threshold (primary sources: MathWorks `expander`, DSP Concepts `DownwardExpanderCore`);
  shared peak-detector idiom with `compressor`. `dynamics` category, `docs/nodes.md` regenerated.
  Unit-tested against the gain law 🧪
- [x] 000209 — 🧩 **Shelving EQ node** (`shelf-eq`) — a low- or high-shelf biquad that lifts or
  drops one end of the spectrum by `gain_db`, leaving the other end at unity (bass/treble of a
  mixing desk), distinct from `biquad` (band removal) and `tone` (tilt). Params `mode`/`freq_hz`/
  `gain_db`; RBJ Audio EQ Cookbook shelving coefficients (primary source), slope `S = 1`, Direct
  Form I; exact passthrough at 0 dB. `filter` category, `docs/nodes.md` regenerated. Unit-tested
  against the A² DC-gain law 🧪
- [x] 000207 — 🧩 **Flanger effect node** (`flanger`) — a short LFO-modulated delay (~1 ms base,
  swept a few ms) summed with the dry signal into a sweeping comb, with `feedback` regeneration
  (`-0.95..=0.95`, negative inverts the reflection) that turns the notches into the classic
  resonant flange. Distinct from `chorus` (longer delay, no feedback → gentle detune). Params
  `rate_hz`/`depth_ms`/`feedback`/`mix`, `effect` category, ranges from primary-source flanger
  implementations; `docs/nodes.md` regenerated. Unit-tested 🧪
- [x] 000172 — 🧩 **Karplus–Strong plucked-string node** (`karplus`) — a **gated** physical-model
  oscillator: each rising `gate` edge fills a delay line of length `sample_rate / pitch` with a
  noise burst (the "pluck"), then feeds it back through a two-point averaging low-pass so the
  timbre darkens and rings down like a real string. `pitch` is latched at pluck time (a string
  does not change length while ringing), `damping` sets the sustain, and `tone` blends between the
  full averaging low-pass (dull) and a bright string. First plucked/percussive voice in the
  library — a new sound class, not a subtractive-synth clone. Unit-tested for silence-until-pluck,
  ring-down decay, retrigger, reset, and pitch tracking recovered by autocorrelation 🧪
- [x] 000173 — 🧩 **Formant (vowel) filter node** (`formant`) — shapes any input into a **vocal**
  timbre with three parallel RBJ band-pass "formants" (F1/F2/F3) summed. The `vowel` parameter
  (summed with a `vowel` CV input, so an envelope/LFO sweeps the mouth shape) **morphs** across
  the five cardinal vowels **a → e → i → o → u** by interpolating the classic sung-vowel formant
  table; `resonance` scales the formants' Q. Makes a buzzy source (saw/pulse/noise) "speak" —
  another new tone class. Unit-tested for finite passthrough, band-pass resonance on F1,
  vowel-dependent frequency response, vowel-CV summing, and reset 🧪
- [x] 000174 — 🧩 **Modal resonator node** (`resonator`) — the "resonator" half of physical
  modelling (complement to the `karplus` exciter): a bank of five high-Q band-pass **modes**
  tuned to partials of a base pitch and summed, so any excitation (impulse, noise burst, drum
  hit, full signal) rings into a pitched, metallic tone. `decay` maps to the modes' Q (ring
  length); `structure` morphs the partials from a **harmonic** series toward an **inharmonic**
  bell/tubular set (1, 2.76, 5.40…); pitch tracks a `pitch` control input. A `q` makeup gain
  keeps the ring audible and its amplitude decay-independent (a high-Q band-pass has a tiny
  transient gain). Unit-tested for ring-after-strike, decay-controls-length, pitch tracking
  (autocorrelation), harmonic-vs-inharmonic difference, and reset 🧪
- [x] 000175 — 🧩 **Granular processor node** (`granular`) — a "grain cloud": continuously
  records the audio input into a 2 s rolling buffer and replays it as a swarm of short,
  overlapping, Hann-windowed **grains** read from a chosen point behind the write head. Because
  playback position is decoupled from the record head it **time-stretches** (`position`, summed
  with a CV input, scrubs the recent past) and **pitch-shifts** (`pitch` — grain playback speed)
  independently; `grain_ms`, `density` (grains/s) and `spray` (position randomisation, seeded
  RNG for deterministic tests) shape the texture from smooth pad to glitchy cloud. A new synthesis
  class. Unit-tested for finite/audible output, silence-without-input, density-adds-energy,
  pitch-brightens-the-output, and reset 🧪
- [x] 000177 — 🧩 **End-to-end interface tests** (`seclab-editor/tests/e2e_interface.rs`) — headless
  journeys driving `EditorApp` through the **same public API the plugin/standalone UI calls**:
  the launch seed, camera hit-testing (click-to-select, drag-to-wire), the inspector's parameter
  edits, and the project RON export/import buttons. Covers the launch invariant (the canvas must
  open on the real **gated** default voice, not a bare oscillator) and a full session
  (add → wire → edit → export → re-import → select). **Caught a real bug on the first run:**
  `PatchView::to_doc` built the document from the graph alone and dropped every edited parameter
  value, so exporting/saving a project silently lost all knob edits — now `to_doc` copies the
  inspector values into the document (regression-guarded by
  `an_edited_parameter_survives_a_project_round_trip`) 🧪
- [x] 000178 — 🧩 **Resizable plugin window** (⚠️ **reverted in 000180**) — wrapped the canvas in
  `nih_plug_egui`'s `ResizableWindow` for a drag-to-resize corner. It broke on the AU/clap-wrapper
  path (resizing left most of the enlarged window black — the host grew the window but egui's
  surface did not track it), so it was reverted. The harmless part — splitting `render` into
  `render_chrome` + `canvas_ui` — was kept.
- [x] 000179 — 🧩 **Fixed control-rate quantum (bounce == realtime)** — the plugin processed the
  host's whole buffer as one engine pass, so block-rate modulation (the `ladder` cutoff is
  retuned once per pass; note gates land at block start) resolved at the host's buffer size.
  A Logic **offline bounce** uses a larger buffer than realtime playback, so the filter's attack
  sweep stepped coarsely and the low-frequency attack thickened — audibly different from
  realtime. `process` now splits the host block into fixed **64-sample quanta**
  (`CONTROL_QUANTUM`) and runs the engine per quantum (`process_in_quanta` + `deliver_to_host_at`
  writing each quantum at its offset), so modulation resolves identically regardless of the host
  buffer. Tested: quanta equal a single pass when the block fits one quantum, and a 1024-sample
  block quantised differs from one big pass in the filter attack 🧪
- [x] 000180 — 🧩 **Revert the resizable plugin window (000178)** — the `ResizableWindow` drag
  corner left most of the window black after a resize on the AU/clap-wrapper path (the host grew
  the window but egui's surface did not track the new size). Reverted to the fixed-size window,
  which renders correctly. The `render` split (`render_chrome` + `canvas_ui`) is kept, and the
  render smoke test is generalised to render the editor at a small **and** a large context size
  (`render_fills_the_context_at_any_size`) — the coverable part; the host↔window surface layer
  where the resize bug lived has no headless test surface. Real host-driven resize waits on
  nih-plug implementing it upstream (`ext_gui_can_resize` still returns `false`) 🧪

### Epic 15 — Panel view (interface constructor)

A **performance-facing control surface** distinct from the node graph — Reaktor's Panel vs
Structure. The graph is where you *build* the instrument; the Panel is what a player *tweaks*.
Built up in slices: an auto-generated panel first, then custom widget placement/binding, then
per-widget styling and a saved layout in the project.

- [x] 000181 — 🧩 **Panel view toggle + auto-panel** — a `ViewMode { Structure, Panel }` with a
  **Blocks / Panel** switch in the toolbar. Blocks is the existing node graph; Panel is a new
  surface that auto-generates one live-bound slider per node parameter (labelled `"<kind>
  <param>"`), each editing the same value through `PatchView::set_param` that the inspector and
  the engine use. `panel_widgets()` returns the binding set as data so it is testable without an
  egui frame. Both the standalone and the plugin get the toggle (they share `render`). Tested:
  starts on Blocks and toggles; the panel lists every node parameter; a panel edit updates the
  shared value; both surfaces render at a small and large size. *(Next: custom widget
  placement/binding, then styling + a saved panel layout in the project.)* 🧪
- [x] 000182 — 🧩 **Grouped panel modules with knobs** — the flat wall of look-alike sliders
  becomes a **rack of titled modules**: `panel_modules()` groups the bindings by node (one framed
  block per param-bearing node) and gives each block a unique title, numbering repeated kinds
  (`pitch-osc 1/2/3`) while leaving a once-only kind bare (`ladder`). Each module renders its
  parameters as **rotary knobs** (reusing the inspector's `knob_widget`, live-bound through
  `set_param`) in a wrapping grid, so the Panel reads like a synth front panel. Model is data —
  tested for grouping/coverage, ordinal titling, and the empty-patch case; both surfaces still
  render at any size. *(Next: custom widget placement/binding, then styling + a saved panel
  layout in the project.)* 🧪
- [x] 000183 — 🧩 **Per-control widget type on the panel** — each panel control is now drawn as
  the [`WidgetKind`] its parameter is assigned (knob / slider / switch), and **right-clicking a
  control opens a menu to change that type** — the first "constructor" gesture on the surface.
  `PanelBinding` carries the `widget`, populated from the slot and honored by both the flat and
  grouped views, so the panel and the inspector stay in lock-step (choosing a control in either
  is reflected in both). Type and value edits go through the same `set_widget` / `set_param`
  paths the inspector uses. Tested: a binding reports its assigned type and tracks a re-assign
  across both views. *(Next: custom widget placement/drag, then styling + a saved panel layout in
  the project.)* 🧪
- [x] 000184 — 🧩 **Draggable panel layout** — panel modules are now **free-positioned**: grab a
  module's **title bar** to drag it anywhere on the surface. Until placed, a module auto-flows into
  a deterministic grid slot (`PANEL_COLS` columns), so a fresh patch still reads cleanly.
  `PatchView::panel_position` / `set_panel_position` hold the placement (view-only — like a widget
  assignment it never touches the audio revision), and `EditorApp::panel_layout` resolves each
  module to its explicit spot or its auto-grid slot. Tested: the auto-grid order, that an explicit
  placement wins, and that moving a module is not audible. *(Next: per-widget styling, then a saved
  panel layout persisted in the project.)* 🧪
- [x] 000185 — 🧩 **Panel layout persisted in the project** — the arrangement now travels with the
  patch. `NodeEntry` gained two optional, presentational fields — `panel_pos` (the module's dragged
  position) and `widgets` (per-parameter control-kind labels) — both `#[serde(default,
  skip_serializing_if)]`, so a patch nobody arranged emits nothing new and older documents still
  load (format stays version 1, forward- and backward-compatible). `PatchView::to_doc` writes them,
  `apply_doc` restores them (positions into `panel_positions`, labels back into each slot's
  `WidgetKind` via `WidgetKind::from_label`), so saving and reopening a project brings the panel
  back exactly. Tested: a placed + retyped panel round-trips through the RON in both `seclab-project`
  (field round-trip / omitted-when-default) and `seclab-editor` (end-to-end export → import). *(Follow-up:
  capture live view-only panel edits into the plugin's DAW-saved state; then per-widget styling.)* 🧪
- [x] 000186 — 🧩 **Plugin saves in-window panel edits into the DAW project** — the plugin used to
  serialize its host state from a `patch_ron` frozen at load, so *any* in-window edit (and a
  rearranged panel in particular) was lost when the DAW project was reopened. The editor now bumps
  a separate `PatchView::view_revision` on presentational edits (panel placement, control type),
  and the plugin's editor mirror re-serializes the live document into the host state
  (`SecLabParams::set_patch_ron`) on **both** audible and view-only changes — rebuilding the audio
  engine only for the audible ones. So a project saved after arranging the panel in the DAW reopens
  with that arrangement. Tested: `view_revision` bumps on placement/retype but not on audible edits
  (and vice-versa), and `set_patch_ron` makes the saved host state carry the edited patch. *(Next:
  per-widget styling.)* 🧪
- [x] 000187 — 🧩 **Module accent colours (panel styling)** — a module can be given an **accent
  colour** (right-click its title → a small preset palette, or "default"); the accent frames the
  module and tints its title, so a panel can be laid out and colour-coded like a real instrument
  front. The colour is view-only (`PatchView::set_panel_color`, bumps `view_revision`) and **saved
  with the patch**: `NodeEntry` gained an optional `panel_color` (`#rrggbb`) field, written by
  `to_doc` and restored by `apply_doc` (a malformed hex falls back to the theme). Tested: hex ↔
  colour round-trip, `view_revision` bumps on recolour but stays inaudible, the field round-trips
  through the project RON (and is omitted when unset), and the end-to-end editor reopen restores
  the accent. *(Next: per-control size and custom labels.)* 🧪
- [x] 000189 — 🧩 **Vertical faders (and faders by default for envelopes)** — added a `Fader`
  widget kind — a vertical fader — rendered by both the panel and the inspector, and offered in the
  right-click control-type menu. Envelope segments now **default** to a fader (`default_widget`
  returns `Fader` for a `*_s` time or `sustain` level), so an ADSR reads as the attack/decay/sustain/
  release fader stack players expect instead of a row of identical dials. Like any control type the
  choice persists with the patch (the `fader` label round-trips through the saved layout). Tested:
  envelope params default to a fader while other params stay knobs, and the label round-trips. *(Next:
  per-control size and custom labels.)* 🧪

### Epic 14 — Minitaur as the default synth

Make the plugin/standalone load a recognisable **Moog Minitaur mono-bass** as its default
sound (instead of the generic gated osc→filter→vca voice), using the clone as the vehicle to
finish the DSP modules and UI it exercises. Minitaur is the **simplest** Epic-13 clone (mono,
2 osc + sub, one ladder filter, envelopes, LFO, glide), so it is the right default and a good
shake-out. Most building blocks exist (incl. `attenuvert` for CV amount), so this is largely
assembly + a default-patch swap + UI polish, not new DSP. Tracked as issue
[#203](https://github.com/ice1x/SecLab/issues/203).

- [x] 000162 — **Minitaur voice spec & fidelity audit** — [docs/synths/minitaur.md](docs/synths/minitaur.md):
  target voice vs. the current `examples/minitaur.ron` (one shared envelope for filter+amp, no
  LFO, bare `add` mixer) with the gap list and the target graph. No new DSP nodes needed —
  `attenuvert` already covers the filter-EG amount, LFO depth, and per-osc level. Baseline
  locked by a `minitaur_is_silent_at_rest_and_sings_on_a_note` test ([#204](https://github.com/ice1x/SecLab/issues/204)) 🧪
- [x] 000163 — **Faithful Minitaur voice** — `seclab_engine::minitaur_patch()` (from which
  `examples/minitaur.ron` is generated, kept in sync by an anti-drift test): **separate filter
  and amp envelopes**, a **leveled oscillator mix** (per-osc `attenuvert`), glide, pinned
  values; tests assert silent at rest, audible + bass on a note, and pitch tracking. The LFO is
  split out to 000167 — routing it to cutoff needs a control-rate mixer (`add`/`attenuvert` are
  audio-typed, and `Audio` is not compatible with `Control`) ([#205](https://github.com/ice1x/SecLab/issues/205)) 🧪
- [x] 000167 — 🧩 **Control-rate math nodes** (`cv-add`, `cv-attenuvert`) + wire the **Minitaur
  LFO** — the audio `add`/`attenuvert` can't carry CV (`Audio` ≠ `Control`), so added their
  `Control`-typed twins (same processors, control ports) and routed
  `lfo → cv-attenuvert(depth) → cv-add ← filter-EG → ladder.cutoff` in `minitaur_patch`; LFO
  depth 0 by default (clean bass, wobble on demand). Closes gap 2 from
  [docs/synths/minitaur.md](docs/synths/minitaur.md) ([#211](https://github.com/ice1x/SecLab/issues/211)) 🧪
- [x] 000164 — **Make Minitaur the default patch** — `seclab_engine::default_patch` delegates to
  `minitaur_patch`, so the plugin/DAW ships the Minitaur bass; the editor's starting patch
  loads the same voice from the committed `examples/minitaur.ron` (auto-laid-out), so the
  standalone opens on it too — both silent-until-note. Fixed a real bug found here:
  `PatchView::apply_doc` was resetting every knob to its registry default on load (a preset's
  VCA `bias 0` sprang open and droned) — it now carries stored per-node values. Engine/
  standalone/editor tests updated ([#206](https://github.com/ice1x/SecLab/issues/206)) 🧪
- [x] 000165 — **UI polish for factory patches** — a **"factory patches"** palette section
  (`crate::factory`: the instrument clones — Minitaur, Model D, Grandmother, Neutron, Edge,
  Minilogue, drum kit — each `include_str!`'d from `examples/`) with a one-click
  `EditorApp::load_factory_patch` that replaces the canvas; an anti-rot test parses every
  entry. Palette **node-category grouping** was already present (headers per `category`); the
  inspector already labels each parameter by name. Richer per-unit inspector annotations are a
  minor visual follow-up left to a human pass ([#207](https://github.com/ice1x/SecLab/issues/207)) 🧪
- [x] 000202 — **Minitaur LFO → pitch destination** — the hardware LFO has **two** independent
  destinations, each with its own amount knob (VCO LFO AMOUNT → pitch, VCF LFO AMOUNT → cutoff;
  per Moog's Minitaur manual), but `minitaur_patch` only wired the cutoff leg (000167). Fanned
  the one LFO out to a second `cv-attenuvert(pitch-depth) → cv-add ← glide → each VCO.pitch`
  (control-rate, since the glided pitch is a `Control` signal); **pitch depth 0 by default** so
  the shipped bass is unchanged, but the panel now has a working vibrato knob. Brings the code
  up to its own spec in [docs/synths/minitaur.md](docs/synths/minitaur.md) 🧪

### Epic 16 — In-app bug reporter & feedback

The **"Report a problem / feature request"** button: an authenticated user submits the
session logs + a screenshot + a short description, and it lands as a GitHub issue on this
repo for triage. **Auth-gated** — no account → no report — via GitHub sign-in (e-mail
sign-in for non-GitHub users is a later phase). Nothing leaves the machine without an
explicit "what will be sent?" review, and any stored secret is scrubbed first.

- [x] 000250 — **GitHub device-flow auth core** (`seclab_ai::github`) — the sign-in the
  reporter gates on. `DeviceFlow::start` requests a device/user code; `poll_once` classifies
  GitHub's token-endpoint reply into a `PollOutcome`
  (`Pending`/`SlowDown`/`Authorized`/`Denied`/`Expired`). Drives the crate's shared
  `HttpTransport` seam, so every path is unit-tested against a mock with **zero network**;
  needs only a **public** `client_id` (no secret in the binary). `AccessToken` redacts the
  token in its `Debug` output so it can never leak to a log 🧪
- [x] 000251 — **Persist the user token in the OS keychain** — a `TokenStore` trait with
  `store`/`load`/`clear` (sign-out) + `is_signed_in`, mirroring the BYOK `keystore` pattern:
  `MemoryTokenStore` (the tested in-session reference / dev default) and, behind the
  `keychain` feature, `KeychainTokenStore` (OS keychain, filed under the app service +
  `github-report-token`). Only the token string is persisted (scope/type are not); neither
  backend is serializable, so the token can't reach disk by accident; `clear` is idempotent 🧪
- [x] 000252 — **Report payload assembly + secret scrubbing** (`seclab_ai::report`) — the
  pure logic that turns a `ReportDraft` (bug/feature + title + description) and a `Metadata`
  stamp (version, build SHA, OS/arch) into the `IssuePayload` (tagged title + Markdown body)
  the GitHub issue carries. `scrub` runs first: it removes every known secret (signed-in
  token, BYOK keys) wherever it appears, then redacts any remaining credential-shaped word
  (`gho_`/`ghp_`/`github_pat_`/`sk-ant-`/`sk-…`) from the logs, preserving layout.
  `IssuePayload::preview` renders the exact text for the "what will be sent?" screen. No IO:
  capturing the live log tail + screenshot and sending belong to 000253 🧪
- [x] 000253 — **Create the GitHub issue via the user's token** (`seclab_ai::github::create_issue`)
  — POSTs an `IssuePayload` to the REST issues endpoint with the signed-in user's bearer token
  (+ the required `User-Agent`), returning the new issue's number + URL (`CreatedIssue`) on 201;
  maps 401 → `AuthError::Unauthorized` (re-sign-in), other non-201 → `Status`. The reporter's
  public OAuth App is baked in: `REPORT_CLIENT_ID` (`Ov23…`, not a secret), `REPORT_REPO_OWNER`
  /`REPORT_REPO_NAME`. Driven by `HttpTransport`, unit-tested with a mock (no network) 🧪
- [x] 000254 — **Reporter orchestration — `ReportSession`** (`seclab_ai::reporter`) — one small
  state machine that ties device-flow sign-in, the token store and issue creation together, so the
  editor button becomes a thin view (same split as `EditSession`/`DesignSession`). `begin_sign_in`
  / `poll_sign_in` (persists the token on authorize) / `is_signed_in` / `sign_out`, and `submit`
  which enforces the **auth gate** (no token → `Unauthorized`; 401 → clears the token so the UI
  re-prompts) and **self-redaction** (the signed-in token is always added to the scrub list, so the
  reporter can't leak its own credential). Driven by `HttpTransport`, unit-tested with a mock 🧪
- [x] 000255 — **Editor "Report a problem / feature request" button** (`seclab_editor::report_panel`)
  — a toolbar button opens a dialog: pick bug/feature, type a title + description, **sign in to GitHub**
  (device flow on a worker thread so the minutes-long authorization never freezes the UI — one worker
  sends the user code, then polls to completion), review **"what will be sent?"** (scrubbed), and
  **Send** files it as an issue via `ReportSession`, linking straight to it. Auth-gated: Send is
  disabled until signed in. Network (sign-in/submit) is `assistant-net`-only like the assistant; the
  dialog + state machine are headless-tested in the base build. Screenshot + live log tail are 000256 🧪
- [x] 000256 — **Attach a live log tail to reports** (`seclab_editor::log_buffer`) — a bounded,
  shareable `LogBuffer` ring sink (the project had no logging): the standalone installs it as a panic
  hook (so a crash is captured) and shares it with the editor, whose reporter snapshots the last ~200
  lines into the issue body. The tail is scrubbed by `ReportSession` before it leaves (and shown in
  the "what will be sent?" preview) 🧪
- [ ] 000257 — **Attach a screenshot to reports** — capture an egui framebuffer via
  `ViewportCommand::Screenshot`. **Blocked on image hosting:** a GitHub issue can't carry an image via
  the user's token (no public upload API; `public_repo` can't create release assets on a repo the user
  doesn't own), so this needs our own hosting — a small Cloudflare Worker + R2 — before the shot can be
  embedded. (UI + backend / needs in-app verification.)
- [x] 000264 — **AI assistant chat in the DAW plugin** — the plugin's `gui` feature now builds
  `seclab-editor` with `assistant-net`, so the embedded editor carries the same chat + Settings
  panels (and Report button) as the standalone, and `seclab_plugin::editor::seeded_app` loads the
  shared `settings.ron` from the per-user modules folder (provider/model chosen in the standalone
  carry over; the key stays in the keychain; "apply / connect" as in the standalone). What had
  kept it out: `nih_plug_egui` needs `Send + Sync` editor state, and the assistant's boxed
  `KeyStore`/`TokenStore` were `!Send` (now `: Send`) and its `mpsc::Receiver`s are `!Sync` (the
  plugin wraps its editor host in a `Mutex`, reached via `get_mut` — never locked per frame).
  Verified on the real artifact: bundled CLAP (10.5 MB) + `auval` pass, and the wrapped `.app`
  window shows the assistant section 🧪
- [x] 000265 — **Runtime plugin identity** (export step 1 of 3) — `seclab_plugin::identity`: a bundle
  may carry `Contents/Resources/identity.ron` (`(name, clap_id)`, validated: printable ≤64-char name,
  `[A-Za-z0-9._-]` reverse-DNS id); our own CLAP entry point (replacing `nih_export_clap!`) serves the
  same nih-plug `Wrapper` but reports that name + id, so a copied bundle is a distinct plugin in the
  host (clap-wrapper derives the VST3 class id from the CLAP id). No file / a broken file keeps the
  built-in `SecLab` / `com.ice1x.seclab`, so the stock plugin and existing DAW projects are
  unaffected. Verified on the real artifact: a copied bundle with an identity lists as
  `com.ice1x.seclab.user.acid-bass` / "Acid Bass" and passes clap-validator 🧪
- [x] 000266 — **Export a patch as its own plugin** (export step 2 of 3) — new crate `seclab-export`
  (the identity type moved here from the plugin, so plugin and exporter share one format):
  `export_plugin(identity, patch_ron, templates, dest, signer)` clones the installed
  `seclab-plugin.{clap,vst3,component}` into `<Name>.{clap,vst3,component}`. The CLAP gets
  `Resources/{patch.vbp,identity.ron}` + a rewritten bundle id/name; each clap-wrapper bundle embeds
  that CLAP as `Contents/PlugIns/<CFBundleExecutable>.clap` (clap-wrapper searches its own PlugIns
  before the system CLAP folders); the AU gets `ice1x: <Name>` and a stable 4-char subtype from the
  id. `PluginIdentity::for_name` derives a deterministic id (slug, + FNV hash when the slug is lossy),
  so re-exporting a name updates that plugin. Built in a staging dir, installed only when every
  bundle is built and ad-hoc signed (nothing half-written on failure); the stock plugin's name/id are
  reserved. Verified on the real artifact (`--example export_installed`, Minitaur patch): all three
  bundles pass `codesign --verify --deep --strict`, the CLAP passes clap-validator as
  `com.ice1x.seclab.user.export-test-bass`, and the AU passes `auval` (`aumu cax0 clAd`), loading the
  embedded CLAP from its own `PlugIns` with the patch's parameters; the stock AU still validates.
  Not verified: a VST3 host load (no VST3 validator here; same clap-wrapper search path) 🧪
- [x] 000267 — **"Export plugin" button** (export step 3 of 3) — `seclab_editor::export_panel`
  behind a new `export` feature (on in the standalone and the plugin's `gui`): a toolbar button opens
  a dialog where the user names the patch, sees the CLAP id + AU code it will get and whether it
  replaces an earlier export, and clicks Export; `EditorApp::start_export` serializes the patch on
  the canvas and `seclab_export::export_plugin` runs on a worker thread (installed templates →
  `~/Library/Audio/Plug-Ins`, ad-hoc signed); the dialog lists what was installed (rescan the DAW).
  The exporter is injected, so the flow is unit-tested and an end-to-end journey (factory patch →
  tweak → export → bundles carry exactly the canvas patch; two names → two plugins; re-export
  replaces one; no stock plugin → explained, nothing written) runs the real exporter on temp
  templates. macOS-only (elsewhere the dialog says so). Verified in the built standalone: the
  toolbar shows the button (the export itself was verified on real bundles in 000266) 🧪

### Epic 17 — Akai MPC standalone plugins (MPC Plugin SDK)

Run SecLab patches **on standalone Akai MPC hardware** (no computer), as instruments and insert
effects. inMusic's [MPC Plugin SDK](https://github.com/inmusic-software/mpc-plugin-builder-sdk)
(MIT, 2026-11) documents the format: a folder `<Manufacturer> - VST - <Name>/` with `plugin.json`,
a Linux shared library speaking the **VST 2.4 binary interface** for each CPU family (32-bit ARMv7
`file32`: X, Live, Live II, One, One+, Key, Force; 64-bit ARM `file64`: Live III, XL, Sample),
`Content/` for the plugin's own files and JSON skins for the touch screen and Q-Link knobs (no
plugin windows). Host: fixed 44.1 kHz, blocks of 32–512 frames, in-place processing, parameter
count fixed at load, chunk state; effects get no MIDI. Needs MPC OS 3.10.1+ with *External Plugin
Support* enabled. The SDK ships a desktop host simulator (`host_sim`) and an ELF/glibc validator
(`validate.py`), so most of this is testable without hardware.

**Same model as "Export plugin" (000261–000267):** a prebuilt template binary + the patch next to
it, so users need no compiler. Our engine (`seclab-core`/`-nodes`/`-runtime`/`-engine`/`-project`)
is pure Rust with no system deps and already builds for wasm, so it cross-compiles to ARM Linux.
**Main risk: CPU** — the SDK puts the 32-bit MPCs at "roughly a 2013 phone", a few percent of one
core per instance; heavy patches (spectral FX, high polyphony) may not fit. Target device for
hardware checks: the owner's MPC One gen 2 (treated as the 32-bit group until verified).

- [x] 000268 — 🏗️ **`seclab-mpc` crate: VST 2.4 binary interface over the engine** — a `cdylib`
  exporting `VSTPluginMain` (magic, dispatcher opcodes the MPC host uses, `processReplacing`,
  parameters as 0–1 floats, programs with indexed names, chunk state, `canDo`), written in Rust
  from the SDK's clean-room ABI description (no Steinberg code). Native build for desktop tests —
  `abi` (layouts pinned for 32- and 64-bit; checked against the SDK header with clang for
  `armv7-linux-gnueabihf`, `aarch64-linux-gnu`, `arm64-apple-macos`), `params` (atomic 0–1
  parameters over `build_mappings`, ≤ 8-char value text, a text state chunk keyed by stable id),
  `synth` (thread split: `Shared` atomics / audio-thread-only `AudioState` / a parked rebuild
  `Worker` handing engines over `engine_swap`; the engine is compiled once for a 64-frame quantum,
  host blocks run in passes cut at MIDI offsets → sample-accurate notes, any block size; effects =
  patches with `audio-in`, host audio through the `AudioBus`, in-place safe; flush-to-zero per
  block), `vst` (dispatcher/process/params, panics caught). Unit tests + an ABI-level test of the
  MPC load sequence. **Verified with the SDK's `host_sim`** on the native build: PASS, 18 checks,
  0 failures (load sequence, prepare + param-0 nudge, blocks 32/512, 200-call parameter sweep,
  chunk round trip byte-identical, all-notes-off silence, no NaN/denormals, 0.2 % CPU on desktop);
  its 3 warnings are the default Minitaur patch peaking ~+0.2 dBFS (000279) 🧪
- [x] 000269 — 🧩 **Patch + identity from the plugin folder** — locate the folder that holds
  `plugin.json` from the library's own path (`/proc/self/maps` / `dladdr`; `MPC_PLUGIN_FOLDER` in
  tests), read `Content/patch.ron`; report exactly the `name` / `manufacturer` / `uid` that
  `plugin.json` declares (the MPC matches skins and projects by them). Missing/broken patch → a
  built-in default, never a crash 🧪
  **Done:** `seclab_mpc::folder` — the patch file is `Content/patch.vbp` (RON; same name as the
  CLAP export's `PATCH_FILE`). `plugin.json` gives name / manufacturer / uid (fourcc, `0x` hex,
  decimal string or number, as the SDK accepts) / version; `isInstrument` or `kind` is read but the
  patch decides effect vs instrument (`audio-in`), a mismatch is reported. Missing folder → the
  built-in identity + patch; broken manifest → built-in identity; missing/broken/non-compiling
  patch → the built-in patch under the folder's identity; problems go to stderr. Unit tests
  (manifest forms, `/proc/self/maps` parsing incl. spaces / `(deleted)`, every fallback) + an
  integration test through `VSTPluginMain`. **Verified with `host_sim`** loading the macOS build from
  a real `VST2 Plugins/Acme - VST - Bass One/` layout (found via `dladdr`, no env var): reports
  "Bass One" by "Acme", uid `AcB1`, version 1200, 12 params — PASS, 17 checks, 0 failures; its 4
  warnings are `examples/first_synth.ron` itself (VCA `bias` 1 → sounds with no note, as
  `docs/first-plugin.md` notes, and peaks above 0 dBFS on a note)
- [x] 000270 — 🧩 **Parameter model** — the exported patch's panel controls become a fixed VST2
  parameter list with stable ids (names ≤ 12 chars, value text ≤ 8); chunk = values by id, so a
  re-export with added/reordered controls still loads old MPC projects; tolerate the host's
  "parameter 0 nudge" on every prepare 🧪
  **Done:** host parameters = the controls shown on the Panel (a control unchecked in "show on
  panel" keeps the patch's value, is not a host parameter and is not saved); ids `n<node>_<index>`;
  names from the registry name minus its unit (`cutoff_hz` → `Cutoff`), with a module tag where
  two would clash (`Ads1 Attack`, `Ads2 Attack`), long words abbreviated, ≤ 12 chars and unique
  for every factory patch; writing back the reported value (the nudge) leaves the value
  bit-identical, so a rebuild-only node never rebuilds on prepare. Unit tests + an ABI test of
  names / count; `host_sim dump` shows `Waveform`, `Freq`, `Cutoff`, `Q`, `Attack`… — PASS
- [x] 000271 — 🧩 **Host-contract conformance, tested with the SDK's `host_sim` in CI** — in-place
  buffers, any block size ≤ the announced one, double `open`, denormal flush, no allocation /
  locking / IO on the audio thread, sample-accurate MIDI for instruments, none for effects 🧪
  **Done:** CI job `mpc / host_sim` clones the SDK at a pinned commit, builds `host_sim`, and runs
  `crates/seclab-mpc/host-sim.sh` on the native Linux build loaded from real `VST2 Plugins/`
  folders — an instrument (`examples/juno60.ron`) and an effect (`tests/fixtures/crusher-fx.vbp`,
  guarded against its builder) — at 32/128/512-frame blocks; any failure fails the job. New
  `tests/audio_thread.rs`: a counting allocator proves zero heap calls on the audio thread across
  MIDI, parameter writes and 400 blocks of odd sizes, and while a background-rebuilt engine is
  swapped in. It found one: the poly voice allocator's `std` mutex allocated its pthread mutex on
  the first note-on (macOS; the CLAP too) — now taken once at build time. The only audio-thread
  lock is that uncontended mutex (all note writers are on one thread). Locally: instrument
  PASS (3 clipping warnings, see 000279), effect PASS 0 warnings, at every block size
- [x] 000272 — **Cross-build + validation** — `cargo-zigbuild` for
  `armv7-unknown-linux-gnueabihf.2.31` and `aarch64-unknown-linux-gnu.2.31` (glibc ≤ 2.31, only
  libc/libm/libpthread/libdl/libgcc_s); a CI job builds both and runs the SDK's `validate.py`; the
  release ships the two template `.so` files 🧪
  **Done:** `crates/seclab-mpc/cross-build.sh` (SDK CPU tuning: Cortex-A17 / Cortex-A55, stripped)
  + `validate.sh` (real plugin folder; `params.json` from `host_sim dump` of the native build); CI
  job `mpc / arm builds` (zig from PyPI in a venv, pinned SDK) uploads both `.so`; the release has
  an `mpc` leg → `SecLab-<v>-MPC-templates.zip`. First CI run: `validate.py` 0 errors — 32-bit ARM
  and 64-bit AArch64 shared objects, needed libs only libc/libm/libpthread/libdl (+ the loader),
  max GLIBC 2.30, `VSTPluginMain` exported, manifest ↔ binary agree; 1 warning (no `version.xml`
  — written with the skins, 000273/000276). Not yet run on the device (000277)
- [x] 000273 — **Skins from the Panel** — generate `Plugin Skins/TUI.json` + `Q-Links.json` from the
  patch's Panel layout in Rust (no Python at export time): pages of knobs/faders/switches, 16
  Q-Link assignments in banks of four (MPCs with fewer knobs page through them); output checked
  against the SDK's schemas / `gen_ui.py` results 🧪
  **Done:** `seclab_mpc::skins` — a Rust port of the SDK's `gen_ui.py` (ordered JSON with the
  firmware's duplicate `version` keys) + a Panel layout: modules in order, each on whole grid
  columns so a Q-Link bank never mixes modules, ≤ 4 columns per tab, tab named after its first
  module (`Adsr 2`, ≤ 8 chars); `version.xml` with `uiversion` 0.1.0.0. **Byte-identical to
  `gen_ui.py`** for both the auto layout and the Panel layout fed to it as `ui.json` (goldens in
  `tests/fixtures/skins/`, regenerated and diffed in CI at the pinned SDK rev); every factory
  patch gets a complete, in-range UI (integration test); `validate.py` on the generated skins: all
  OK (`write_skins` example in `validate.sh`). **Limits:** sliders only — knobs / faders /
  switches need the SDK's film-strip image kit (follow-up 000280); `juno60` needs 8 tabs, more
  than the MPC's 6 function keys (the SDK calls tabs beyond the sixth untested)
- [x] 000274 — 🧩 **Knob FX mapping for effects (MPC Sample)** — `knobs` / `shiftKnobs` in
  `plugin.json`: the 6 most important controls of an effect patch, labelled 🧪
  **Done:** `seclab_mpc::knobfx` — Panel order with mode-like controls (`kind`, `mode`,
  `waveform`, `sync`…) after the continuous ones, routing (`channel`) never; 3 on the knobs, 3 on
  SHIFT (`shiftKnobs` omitted when empty, hiding the SHIFT indicator); labels = the control's own
  short name ≤ 8 chars, module-tagged only on a clash; `shortName` ≤ 12 cut at a word boundary.
  `write_skins` adds them to an effect's `plugin.json`; `validate.sh` now validates an effect too —
  `validate.py` resolves knob 1–3 → Cutoff / Q / Bits, SHIFT 1–3 → Downsamp / Mix / Kind, all OK.
  Device check on an MPC Sample: none available (the owner has an MPC One gen 2)
- [ ] 000275 — **CPU budget** — measure the engine per patch on ARM (bench on the 32-bit target +
  timing on the device), then estimate at export time and warn when a patch likely exceeds the
  32-bit budget (the SDK: well under 15 % of a core at 128-frame blocks) 🧪
- [x] 000276 — **"Export for MPC" in the editor** — writes `<Manufacturer> - VST - <Name>/`
  (`plugin.json` with a deterministic `uid` from `PluginIdentity`, both `.so`, `Content/patch.ron`,
  skins, `kind` = instrument/effect from the patch's audio input) to a chosen drive/folder under
  `VST2 Plugins/`, or as a zip; end-to-end test on temp templates like 000267 🧪
  **Done:** `seclab_export::mpc::export_mpc` — staged then moved into place, so a failure writes
  nothing; `plugin.json` (manufacturer `ice1x`, numeric version, `uid` = 4 printable chars from the
  CLAP id, first uppercase — same name, same id), both templates copied unchanged as
  `VST/<slug>-arm32/64.so`, `Content/patch.vbp` (the CLAP export's file name, not `patch.ron`),
  skins + `version.xml`, Knob FX keys for effects; `<dest>` may be a drive root or its
  `VST2 Plugins`. The editor's Export dialog has a **CLAP / VST3 / AU | Akai MPC** switch (MPC:
  drive + templates folder, works on every OS — no signing). Tests: unit (layout, read-back
  through `seclab_mpc::folder::load`, effect Knob FX, re-export replaces, failures install
  nothing, ids spread) + dialog tests + an end-to-end editor journey (`tests/export_mpc.rs`).
  CI's `validate.sh` now validates real exports (instrument + effect) built from the ARM
  templates. **Not done:** the zip output (the folder is what gets copied to the drive anyway)
- [ ] 000277 — **Verify on hardware (owner's MPC One gen 2)** — install from USB/SD, load an
  instrument and an effect, Q-Links, presets, save + reload a project, CPU meter; record what the
  32-bit device actually sustains. Needs the owner's device
- [x] 000278 — **Docs** — "SecLab on the MPC" user guide (enable External Plugin Support, install,
  limits), README feature line (the `NOTICE` credit for the MPC Plugin SDK landed with 000273)
  **Done:** `docs/mpc.md` — requirements (MPC OS 3.10.1+, Enhancements switches, MPC Sample's
  own switch + SD Card Access), the export steps, how the Panel becomes the MPC UI, current
  limits (sliders only, > 6 tabs, unmeasured 32-bit CPU, loud factory patches, no MIDI to
  effects) and troubleshooting — all from the SDK's docs, marked experimental / not yet on
  hardware; README feature line, download row and getting-started link
- [x] 000279 — **Minitaur default patch peaks above 0 dBFS** — the SDK's `host_sim` reports ~+0.1–0.3
  dBFS peaks (4–10 samples over 1.0 in 2 s) on a single held note of the default patch at every
  block size; the same patch plays in the CLAP. Trim the output level in `minitaur_patch()` (and
  regenerate `examples/minitaur.ron`) so a held note stays under full scale — the MPC mixes
  plugins into its own bus, where hot plugin output clips first. Also seen by `host_sim`:
  `examples/juno60.ron` peaks ~+5.5 dBFS on a 4-note chord, `examples/first_synth.ron` above
  0 dBFS on one note — review factory-patch output levels / polyphonic headroom together 🧪
  **Done:** `crates/seclab-mpc/tests/factory_levels.rs` plays every factory patch through the
  MPC plugin's own path (`instantiate` → `process`) the way `host_sim` does — velocity 100, on at
  0.1 s, off at 1.2 s, 44.1 kHz — as a note (60), the CI chord (48/55/60/64) and a drum hit
  (36/38/42), and requires every peak ≤ −1 dBFS and no patch silent on all three. 23 patches
  were at or over 0 dBFS (MS-20 +11, metallic_shift +6.9, auto_wah +6.5, tremolo +6.0,
  first_synth +5.8, Juno-60 chord +5.5, delay +4.4, …, Minitaur +0.1, drumkit +0.4 on a joint
  hit). Each was scaled at its existing linear output stage (`gain`, or a VCA's bias/amount —
  the Juno-60's four voice VCAs together) to ≈ −3 dBFS at its worst; `auto_pan` / `auto_wah`
  had none and got an output `gain`. `minitaur_patch()` VCA amount 1.0 → 0.7, RON regenerated
- [x] 000280 — **Knob / fader / switch skins** — render or ship a film-strip image kit (the SDK's
  `make_ui_kit.py` output, MIT) and emit `knob` / `fader` / `switch` controls from the Panel's
  per-control widget kind; discrete parameters (waveform, mode) as switches / menus with
  `replacementStrings` labels. Check on the device (000277) 🧪
  **Done (knobs / faders; switches split out to 000281):** `seclab_mpc::skins::panel_looks`
  draws each host parameter the way the Panel does — the inspector's control type, default
  `seclab_project::default_widget_label` (now shared with the editor: fader for envelope
  segments, knob otherwise); a Panel slider stays the MPC's generic slider; a range symmetric
  about zero is centre-zero. Port of `gen_ui.py`'s kit components (`knobUni/Bi` 90-px film strip,
  `faderUni/Bi` 248-px horizontal strip, first-use definition order); the SDK's pre-rendered
  `mpc-red` `knob_*` / `fader_h_*` PNGs ship in `crates/seclab-mpc/ui-kit/` (MIT, NOTICE) and are
  copied into `Plugin Skins/` as used (the plugin binary itself carries none). Golden: the
  Juno-60 Panel through `gen_ui.py` (kit widgets, explicit polarity) is byte-identical; CI also
  `cmp`s the shipped PNGs with the SDK's and with what `make_ui_kit.py` renders. Not yet seen
  on the device (000277)
- [x] 000281 — **Switches and menus for discrete parameters** — give the registry's stepped
  parameters (waveform, filter kind, mode, sync, voice) their choice names, show them as the
  VST display text (so `host_sim` / `gen_ui.py` see `choice` / `bool` kinds and the MPC shows
  `Saw`, not `1.000`), and draw a Panel switch as the kit's toggle (bool) or 2–4-way segment
  buttons, a longer list as a knob with the menu overlay; `replacementStrings` for every discrete
  parameter. Golden against `gen_ui.py` as for 000280 🧪
  **Done:** `seclab_core::Parameter` gained `choices` (`Parameter::choice`, `choice_label`;
  omitted from serialized output when empty). The registry's 11 stepped parameters are choices
  named next to their decoders — `waveform` Sine/Saw/Sqr/Tri, filter `kind` LP/HP/BP/Notch, noise
  White/Pink, shelf Low/High, waveshaper Sat/Clip/Fold, LFO `sync` Off/On and `division`
  1/1…1/16 — with a test that each name abbreviates what its decoder returns; ranges and
  defaults unchanged. The MPC plugin's display shows the name, so the SDK's `host_sim` dumps
  them as `choice` (`sync` as `bool`). Skins: a discrete control gets the menu overlay
  (`knobUniMenu`, `faderUniMenu`, `sliderWithFocusMenu`); a Panel *switch* is a `toggle`
  (bool) or `radio2`–`radio4` with captions, more than four stays a knob + menu;
  `replacementStrings` for every discrete parameter shown; toggle / segment PNGs from the SDK
  kit. Goldens: a dedicated switch patch (`tests/fixtures/switches.vbp`) and Juno-60 through
  `gen_ui.py`, byte-identical; `host-sim.sh` now fails if a host_sim dump drifts from its
  fixture `params.json` (`UPDATE_FIXTURES=1` rewrites). Not yet seen on the device (000277)
- [x] 000282 — **Choice names in the editor and the plugin** — the registry names its stepped
  parameters' positions since 000281; show them wherever a value is printed, not only on the MPC 🧪
  **Done:** `seclab_editor::widgets::value_text` (the choice name, else the number to three
  decimals) prints every Panel / inspector value and the switch's current position — headless
  test: the default Minitaur Panel paints `Saw` and `Sqr`. The plugin's discrete `FloatParam`s
  format to and parse from the names (`Parameter::choice_value`, case-insensitive; a number is
  still accepted), staying float parameters so ranges, automation and saved state are unchanged.
  The Panel's default control for a choice is still a knob (switching it to *switch* would change
  every existing patch's Panel — left for the owner to decide)

**Maintaining the list:** mark `[x]` when done, do not reuse numbers; add new tasks at
the end with a new global number (000182, …); split a large task into 🧩 subtasks with
their own numbers.
