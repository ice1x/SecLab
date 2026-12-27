# Changelog

All notable changes to SecLab are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## Versioning

Two independent version numbers matter in this project:

- **Crate / release version** — a single workspace-wide version (`version.workspace` in the
  root `Cargo.toml`), currently **0.1.0-beta.1** — the first public beta. The project is
  **pre-1.0**, so the API and patch format may still change between releases. This version
  follows [Semantic Versioning](https://semver.org/) — MAJOR.MINOR.PATCH, with `-beta.N`
  pre-releases — and each release moves the accumulated _Unreleased_ notes under a dated
  heading whose `### Highlights` the GitHub Release page quotes (`cargo xtask release-notes`).
- **Project format version** — the on-disk `.ron` patch format has its own version
  (`seclab_project::FORMAT_VERSION`), currently **1**, with backward loading supported down to
  `MIN_SUPPORTED_VERSION` via the migration path. This number changes only when the patch
  file schema changes, independently of the crate version. Bumping it belongs in a
  _Changed_ entry here.

## [Unreleased]

### Added

- **Choices by name, and switches on the MPC (000281, Epic 17).** Parameters that pick from a
  list (waveforms, filter types, noise colour, shelf side, waveshaper curve, LFO sync and note
  division) now carry their position names in the node registry. The MPC shows the name instead
  of a number and opens a list on double-tap; a Panel *switch* becomes an on/off toggle or two
  to four segment buttons. Output is byte-identical to the MPC SDK's `gen_ui.py`. Values and
  ranges are unchanged, so saved patches load as before.

- **Knobs and faders on the MPC (000280, Epic 17).** An MPC export now draws each control the
  way the Panel does: film-strip knobs and faders from the MPC Plugin SDK's red UI kit, or the
  MPC's plain slider where the inspector says slider. Ranges centred on zero (detune, amounts)
  are drawn from the centre. The kit images are copied into the plugin folder as used; the
  output is byte-identical to the SDK's `gen_ui.py` for the same layout. The Panel's default
  control rule (faders for envelope stages, knobs otherwise) moved into `seclab-project` so the
  editor and the MPC export share it. Switches for discrete parameters follow in 000281.

- **"SecLab on the Akai MPC" guide (000278, Epic 17).** `docs/mpc.md`: what the MPC needs,
  exporting, how the Panel becomes the MPC's pages and knobs, current limits, troubleshooting.

- **Export for MPC (000276, Epic 17).** The Export dialog has an "Akai MPC" option: name the
  patch, pick the MPC's drive and the folder holding the MPC templates (from the release's
  `SecLab-<version>-MPC-templates.zip`), and it writes a ready plugin folder into
  `VST2 Plugins` — with the touch-screen UI, Q-Links and, for effects, the MPC Sample knobs.
  Not yet tried on an MPC (000277).

- **Effects as Knob FX on the MPC Sample (000274, Epic 17).** An effect patch's six most
  useful Panel controls are mapped to the MPC Sample's three knobs and their SHIFT layer, with
  short labels.

- **MPC touch-screen UI from the Panel (000273, Epic 17).** The MPC plugin folder gets its
  `Plugin Skins` (tabs of controls + Q-Link knob assignments) generated from the patch's Panel,
  one module per bank of four Q-Links, in the exact format of the MPC Plugin SDK's generator.

- **MPC builds for both CPU families (000272, Epic 17).** The MPC plugin is cross-built for the
  32-bit (MPC One / Live / X) and 64-bit MPCs, checked with the MPC Plugin SDK's validator in CI,
  and the release attaches both libraries (`SecLab-<version>-MPC-templates.zip`) for the upcoming
  "Export for MPC".

- **MPC host-contract checks in CI (000271, Epic 17).** Every change now runs the MPC Plugin
  SDK's host simulator against the MPC build (an instrument and an effect, several block sizes),
  and a test proves the audio thread never allocates.

- **MPC parameters follow the Panel (000270, Epic 17).** On the MPC a patch shows the controls
  that are on its Panel, under short names that fit the screen (`Cutoff`, `Ads2 Attack`);
  controls hidden from the Panel keep the patch's setting.

- **MPC plugin reads its folder (000269, Epic 17).** The MPC library finds its own plugin
  folder, takes the name, manufacturer, id and version from `plugin.json` and the patch from
  `Content/patch.vbp`. A missing or broken patch falls back to the built-in one instead of
  failing to load.

- **Akai MPC plugin core (000268, Epic 17).** New `seclab-mpc` crate: a `cdylib` speaking the
  VST 2.4 binary interface the standalone Akai MPC loads (inMusic MPC Plugin SDK), over the same
  engine as the CLAP. Sample-accurate MIDI, any host block size, effect patches (`audio-in`) take
  host audio in place, parameters and project state survive reloads. Passes the SDK's host
  simulator. Not yet packaged for the MPC: loading a patch from the plugin folder, ARM builds and
  "Export for MPC" are the next Epic 17 tasks.

- **UI tour GIF in the README (000089).** `cargo xtask readme-tour` opens six factory patches
  (Panel and Blocks views) in the standalone's self-screenshot mode and encodes them into a
  looping `docs/images/tour.gif`. It is reproducible and needs no screen recording. The README's
  two screenshots are re-captured with it.

### Changed

- **Choices show their names in the editor and the plugin (000282).** A waveform, filter type
  or other pick-from-a-list control now reads `Saw` / `LP` instead of `1.000` on the Panel, in
  the inspector and on the switch control, and the CLAP / VST3 / AU parameter shows and accepts
  the name in the host (typing a number still works). Values, ranges and automation are
  unchanged.

- **Audio settings live in the status strip.** The audio-settings window (device, sample rate,
  buffer, MIDI input) used to be a collapsed floating window parked in the top-left corner,
  covering the sidebar and the panel header. The status strip's device readout
  (`⚙ <device> @ <rate> Hz / <block> frames`) is now a toggle button. The window only exists
  while it is open, and it opens just above the strip.

### Fixed

- **Factory patches no longer play above full scale (000279).** Played the way the MPC SDK's
  `host_sim` plays an instrument (a note, a four-note chord, a kick + snare + hat hit), 23 of
  the 50 factory patches peaked at or over 0 dBFS — the MS-20 at +11 dBFS, the Juno-60 chord at
  +5.5, the Minitaur default at +0.1. Each loud patch is turned down at its existing output stage
  (a `gain`, or a VCA's level) to about −3 dBFS at its worst; `auto_pan` and `auto_wah` get an
  output `gain`. Only levels change, not the sound. A new test keeps every factory patch under
  −1 dBFS. Saved projects are not touched.

- **No heap allocation on the first note (macOS).** The polyphonic voice allocator's lock
  allocated on the audio thread the first time a note played; it is now set up when the patch
  is built.

- **Bundle versions in `Info.plist`.** The macOS bundles carried the bundlers' defaults instead
  of the SecLab version: `1.0.0` (CLAP), `0.16.0` (AU, app), and an empty / literal
  `MACOSX_BUNDLE_SHORT_VERSION_STRING` (VST3). `cargo xtask bundle*` now passes the workspace
  version to clap-wrapper (`CLAP_WRAPPER_BUNDLE_VERSION`) and stamps every bundle's
  `Info.plist`: `CFBundleShortVersionString` / `CFBundleVersion` get the numeric core
  (`0.1.0`), `CFBundleLongVersionString` the full version (`0.1.0-beta.1`), and the AU's
  `AudioComponents` version the matching integer (`auval`: *Component Version 0.1.0*). Note for
  testers: the AU's component version goes from 0.16.0 to 0.1.0 — a host that caches AU
  versions rescans it once.

## [0.1.0-beta.1] - 2026-11-19

### Highlights

The first public beta of SecLab — build synths and effects visually and export each one as its
own plug-in.

- **Visual patch editor** — 86 DSP blocks in 11 groups (oscillators, filters, envelopes, LFOs,
  sequencers, dynamics, effects), typed ports, undo/redo, reusable macros, and a **Panel** view
  that turns every patch into a playable control surface.
- **Export plugin** — name a patch and it is installed as its own CLAP + VST3 + AU (macOS), a
  separate instrument in your DAW. No compiler needed.
- **AI assistant** — describe a sound and get a validated patch with its control panel, in the
  standalone app and inside the DAW. Works with Anthropic, OpenAI-compatible APIs, or a local
  model (Ollama, LM Studio, llama.cpp); keys stay in the OS keychain.
- **49 factory patches** — classic-inspired synths (Minitaur, Minimoog, Juno-60, MS-20, SH-101,
  TB-303…) and showcase patches for the new spectral effects: vocoder, phase-vocoder pitch
  shifter, spectral freeze/blur/gate, robotize, whisperize, frequency shifter, flanger, EQs.
- **Every format** — CLAP, VST3 and AUv2 with the full editor inside the DAW plus a standalone
  app on macOS (with a `.pkg` installer); CLAP, VST3 and the standalone on Windows and Linux.
- **Built-in bug reporter** — *Report* files a GitHub issue with the log attached, showing
  exactly what is sent.
- **Free beta** — the official binaries are free to use, including for music you release
  ([beta EULA](https://github.com/ice1x/SecLab/blob/main/EULA-BETA.md)).

### Added

- **Standalone self-screenshot mode (docs).** `SECLAB_SCREENSHOT=<out.png>` makes
  `seclab-standalone` open the patch in `SECLAB_SCREENSHOT_PATCH` (optional) on the surface in
  `SECLAB_SCREENSHOT_VIEW` (`blocks`/`panel`), save a PNG of its own window and quit — no OS
  screen-recording permission needed. Used for the README screenshots in `docs/images/`.

- **Public-beta release pipeline.** A `v*` tag now produces a **draft GitHub pre-release** with
  every file attached, a `SHA256SUMS.txt`, and notes taken from this CHANGELOG plus install
  instructions — published by hand after a check. macOS ships a **`.pkg` installer** (CLAP,
  VST3, AU and the app system-wide, one choice per format, the beta EULA as its license page,
  AU cache refresh) next to per-format zips; bundles are ad-hoc signed when no Developer ID is
  configured. New `cargo xtask sign-adhoc`, `package-macos` and `release-notes` (which refuses a
  tag that does not match the workspace version or has no CHANGELOG section). Asset names are
  now `SecLab-<version>-{macOS-arm64,Linux-x86_64,Windows-x86_64}…`.

- **"Export plugin" button (000267).** The editor toolbar (standalone and DAW plugin) has an
  **Export plugin** dialog: name the patch and it is installed as its own CLAP/VST3/AU in your
  plug-in folders — rescan in the DAW and it shows up as a separate instrument. Re-exporting a
  name updates that plugin. macOS only for now; needs the stock SecLab plugin installed.
- **Export a patch as its own plugin (000266).** New `seclab-export` crate: clones the installed
  SecLab CLAP/VST3/AU into `<Name>.clap/.vst3/.component` carrying the patch and its own identity
  (the VST3/AU embed their own CLAP copy), gives the AU its own name and subtype, ad-hoc signs and
  installs them — so each exported patch shows up in the DAW as a separate plugin. Try it with
  `cargo run -p seclab-export --example export_installed -- <patch.vbp> "<Name>"`; the editor
  button follows (000267).
- **Runtime plugin identity (000265).** A plugin bundle can now carry
  `Contents/Resources/identity.ron` with its own display name and CLAP id; SecLab's own CLAP
  entry point (replacing `nih_export_clap!`) reports them to the host, so a copy of the bundle
  is a separate plugin (and, through clap-wrapper, a separate VST3 class). Without the file the
  plugin is the stock `SecLab` / `com.ice1x.seclab`. First step of exporting a patch as its own
  plugin.
- **AI assistant chat in the DAW plugin (000264).** The CLAP/VST3/AU editor now has the same
  assistant section as the standalone: describe a sound in plain language, review the proposed
  blocks/interface diff, apply it to the patch — which the plugin rebuilds and plays inside the
  DAW. Provider/model settings are shared with the standalone (`settings.ron` in the per-user
  modules folder); API keys stay in the OS keychain. The headless/default build (and the
  clap-validator gate) remains network-free.

- **VST3 for Linux and Windows (000262).** `cargo xtask bundle-vst3` now builds the clap-wrapper
  VST3 on all three OSes, and the Linux/Windows release zips carry `seclab-plugin.vst3` next to
  the CLAP (install it in `~/.vst3` or `%COMMONPROGRAMFILES%\VST3`, with the `.clap` in the
  matching CLAP folder). AUv2 and the wrapped `.app` stay macOS-only and now say so up front.
  Fixed along the way: xtask found "the first `.clap`" in `target/bundled`, so a stale
  pre-rename bundle could be validated or exported instead of `seclab-plugin.clap`.
- **Freeware beta EULA for the official binaries (000259).** New `EULA-BETA.md`: the distributed
  pre-release builds (standalone + CLAP/VST3/AU) are free to install and use — including to make and
  sell music — but may not be redistributed, modified or reverse-engineered; it discloses the opt-in,
  public bug-reporter diagnostics and carries the "VST" trademark notice. The source code stays under
  the PolyForm Strict License (`LICENSE`); README's License section now explains the two documents.
  Governing law is phrased neutrally (Licensor's country of residence, consumer mandatory law
  preserved) rather than naming a jurisdiction.
- **Attach a live log tail to bug reports (000256).** The project had no logging stack, so a report
  had nothing to carry. New `seclab_editor::log_buffer::LogBuffer` — a bounded, clonable ring sink:
  the standalone installs it as a **panic hook** (so a crash is captured for the next report) and
  shares the same handle with the editor, whose report dialog snapshots the last ~200 lines into the
  issue body. The tail is scrubbed for secrets by `ReportSession` before it leaves and is shown in the
  "what will be sent?" preview. (Screenshots are deferred to 000257 — a GitHub issue can't carry an
  image via the user's token without our own image hosting.)
- **In-app "Report a problem / feature request" button (000255).** The reporter is now wired into the
  editor (`seclab_editor::report_panel`): a toolbar button opens a dialog where the user picks
  bug/feature, types a title and description, **signs in with GitHub** (the device flow, run on a
  worker thread so the minutes-long browser authorization never freezes the UI — one worker reports the
  user code to show, then polls to completion), reviews a scrubbed **"what will be sent?"** preview, and
  sends the report, which lands as a GitHub issue the dialog links straight to. Reporting is auth-gated
  — Send stays disabled until the user is signed in. The network work (sign-in and issue creation) is
  compiled only under the `assistant-net` feature, exactly like the assistant, so the wasm/plugin
  builds stay free of the HTTP/keychain stack; the dialog and its state machine are unit-tested in the
  base build. Attaching an egui screenshot and a live log tail is the next slice (000256).
- **Reporter orchestration — `ReportSession` (000254).** One small state machine (`seclab_ai::reporter`)
  that ties the in-app bug reporter's pieces together — device-flow sign-in, the keychain token store
  and issue creation — so the editor's "Report a problem" button (000255) is a thin view over it, the
  same split the assistant uses (`EditSession` / `DesignSession`). It exposes `begin_sign_in` /
  `poll_sign_in` (persists the token on authorize) / `is_signed_in` / `sign_out`, and `submit`, which
  owns two safety properties so the UI can't get them wrong: the **auth gate** (no stored token →
  `AuthError::Unauthorized`, and a 401 clears the token so the UI re-prompts a sign-in) and
  **self-redaction** (the signed-in token is always added to the scrub list before the payload is
  built, so the reporter can never leak its own credential into an issue). Driven by the shared
  `HttpTransport` seam and unit-tested against a mock with zero network. Wiring the egui button +
  screenshot + live log-tail capture is the final slice (000255).
- **Create the report as a GitHub issue via the user's token (000253).** The network step of the
  in-app bug reporter (Epic 16): `seclab_ai::github::create_issue` POSTs an `IssuePayload` to the
  GitHub REST issues endpoint authenticated as the signed-in user (bearer token + the required
  `User-Agent`), returning the new issue's number and URL (`CreatedIssue`) on HTTP 201 so the app can
  link the user straight to their report. HTTP 401 maps to `AuthError::Unauthorized` (prompt a fresh
  sign-in); any other non-201 status becomes `AuthError::Status`. The reporter's **public** OAuth App
  is baked in as `REPORT_CLIENT_ID` (`Ov23…` — a client ID is public by design, not a secret),
  alongside `REPORT_REPO_OWNER`/`REPORT_REPO_NAME`. Like the rest of the module it drives the shared
  `HttpTransport` seam, so it is unit-tested against a mock and opens no socket in the default build.
  Capturing the screenshot + live log tail and wiring the editor button follow in 000254.
- **Report payload assembly + secret scrubbing (000252).** The pure logic behind the in-app bug
  reporter's submission (Epic 16): `seclab_ai::report` turns a `ReportDraft` (bug/feature + title +
  description) and a `Metadata` stamp (crate version, build commit, OS/arch) into the `IssuePayload`
  (a tagged title and a Markdown body) the GitHub issue will carry. Before assembly, `scrub` runs the
  privacy pass — it removes every known secret (the signed-in token and any BYOK API keys) wherever it
  appears in the description or logs, then redacts any remaining credential-shaped word
  (`gho_`/`ghp_`/`github_pat_`/`sk-ant-`/`sk-…`), preserving the log's layout so a token can't swallow
  the next line. `IssuePayload::preview` renders the exact bytes for a "what will be sent?" review, the
  same consent discipline the assistant uses for outgoing requests. The module is pure (no IO): the
  live log tail, the egui screenshot and the actual issue POST land with the editor wiring (000253).
- **Keychain persistence for the signed-in GitHub token (000251).** Builds on the device-flow core:
  a `TokenStore` trait (`store` / `load` / `clear` for sign-out / `is_signed_in`) mirroring the BYOK
  `keystore` pattern, with `MemoryTokenStore` (the tested in-session reference and dev default) and,
  behind the `keychain` feature, `KeychainTokenStore` persisting to the OS keychain under the app's
  service name and a fixed `github-report-token` account. The token is a secret: only the token string
  is stored (the scope/type from `AccessToken` are not persisted), neither backend is serializable so
  it cannot reach disk by accident, and `clear` is idempotent so signing out when already signed out is
  not an error.
- **GitHub device-flow auth core for the in-app bug reporter (000250).** First slice of the planned
  "Report a problem / feature request" feature (new Epic 16): the sign-in it gates on. Reporting will
  be available only to an authenticated user (no account → no report), and rather than build an account
  system SecLab signs the user in with their existing GitHub account via the OAuth **device flow** (the
  same flow `gh auth login` uses). New `seclab_ai::github` module: `DeviceFlow::start` requests a
  device/user code and `poll_once` classifies GitHub's token-endpoint reply into a `PollOutcome`
  (`Pending` / `SlowDown` / `Authorized` / `Denied` / `Expired`). It drives the crate's existing
  `HttpTransport` seam, so all 14 paths are unit-tested against a mock with **zero network**, and needs
  only a **public** `client_id` — no secret ships in the binary. `AccessToken` redacts the token in its
  `Debug` output so it can never leak into a log or panic. Token persistence (keychain), payload
  assembly + secret scrubbing, issue creation and the editor button follow in 000251–000253.

### Changed

- **README rewritten for the public beta.** It now leads with what SecLab does for a musician:
  screenshots, features, use cases, downloads, a step-by-step macOS install (installer,
  Gatekeeper's *Open Anyway*, `xattr` for the zips), Windows/Linux folders, feedback and the
  license split; the developer quick start moved to a "For developers" section.

- **Export finds a system-wide SecLab install.** "Export plugin" now looks for the stock
  SecLab plugin in `~/Library/Audio/Plug-Ins` first and then in `/Library/Audio/Plug-Ins`
  (where the macOS `.pkg` installer puts it), format by format; exports still go to the
  per-user folders and never touch the system-wide install.

- **CI runners: `macos-14` → `macos-15` (000260).** GitHub Actions retired the macOS 14 images on
  2026-11-02 ([runner-images#13518](https://github.com/actions/runner-images/issues/13518)); the
  first push after that failed every job in 0 s with "The configuration 'macos-14-arm64-us-default'
  is not supported". All [`ci.yml`](.github/workflows/ci.yml) jobs now run on `macos-15` (still
  Apple Silicon), the clap-validator cache key follows the image, and the workflow header records
  that the image label is a perishable pin to bump on the next retirement announcement.
- **Move CI onto GitHub-hosted runners (000258).** Now the repo is public, GitHub-hosted macOS
  minutes are free, so [`.github/workflows/ci.yml`](.github/workflows/ci.yml) runs every job on
  `macos-14` (Apple Silicon / ARM64) instead of the developer's self-hosted Mac — CI no longer
  depends on that machine being online. Each ephemeral job installs its toolchain
  (`dtolnay/rust-toolchain`) and restores the cargo/target cache (`Swatinem/rust-cache`); the
  `clap-validator` gate `cargo install`s and caches the validator; `coverage` installs
  `cargo-llvm-cov`. To make this possible, `seclab-library`'s `drevo` dependency changed from an
  absolute local path to a **pinned git revision** of `ice1x/drevo`: Cargo resolves optional
  dependencies for the lockfile even when their feature is off, so the old absolute path made every
  workspace command (`cargo fmt`, `cargo test --workspace`, even `cargo metadata`) fail on any
  machine without that exact directory. drevo is still only compiled under `--features library`;
  local live-development against a drevo checkout uses an uncommitted `[patch]` in SecLab's root
  `Cargo.toml` (see the comment in `crates/seclab-library/Cargo.toml`). An earlier version of this
  note recommended a `paths` override in the user-global `~/.cargo/config.toml`; that override
  applies to every cargo project on the machine and broke dependency resolution in other drevo
  checkouts, so it is no longer recommended.

- **Release bundles for macOS, Linux and Windows on hosted runners (000090, 000261).**
  [`release.yml`](.github/workflows/release.yml) leaves the self-hosted Mac: the macOS leg now runs
  on `macos-15` (CLAP + VST3 + AUv2 + wrapped standalone, as before), and two new legs build the
  CLAP with the embedded editor plus the native `seclab-standalone` on `ubuntu-latest` and
  `windows-latest`. Every leg zips its bundles with `LICENSE`/`NOTICE`/`EULA-BETA.md` and uploads
  `SecLab-{macos-arm64,linux-x86_64,windows-x86_64}`. The parked `cross-platform.yml` is folded into
  [`ci.yml`](.github/workflows/ci.yml) as an advisory PR-only `clippy & test (ubuntu-latest /
  windows-latest)` matrix job (Linux installs `libasound2-dev` for cpal/midir and the X11/GL headers
  the plugin editor's `x11` crate links). Its first runs found two real portability bugs: the
  `modules_dir_from` unit test used a literal `/data/root`, which is not an absolute path on Windows
  (no drive letter) — it now derives its root from `std::env::temp_dir()`; and the `docs/nodes.md`
  byte-equality guard received a CRLF file on Windows (git `autocrlf`) — a new repo-wide
  `.gitattributes` pins `eol=lf` and the test compares line-ending-neutrally. Then a third, in the
  format itself: `seclab_project::to_ron` (and `ModMatrix::to_ron`) used `ron::PrettyConfig::default()`,
  whose newline is the platform's — so a patch saved on Windows was a different file byte-for-byte.
  Both now serialise through a shared `io::ron_pretty()` that pins `"\n"`; the patch format is one
  format on every OS (tests added). `cargo xtask bundle-*` also stopped trusting a bare
  `target/clap-wrapper` directory: a CI cache restored it hollow (no `CMakeLists.txt`) and cmake
  failed, so the checkout is now validated by that file and re-cloned when hollow.
  [docs/releasing.md](docs/releasing.md) rewritten for the three legs.

- **Scrub the previous project name from the docs (000249).** After the git history was squashed for the
  public launch, the only remaining occurrences of the old brand (and its crate-prefix initials) were
  the rename-documenting entries in this changelog and `docs/backlog.md`. Those entries were rewritten
  in neutral wording — describing what each rename produced rather than what it replaced — so a full
  case-insensitive audit of the tree now finds zero occurrences of the previous name in any variant.
- **Slim the README; move the plan and design docs out of it (000248).** The README had grown past
  1100 lines, dominated by the full task backlog and a long AI-assistant design essay. The roadmap and
  task checklist now live in [`docs/backlog.md`](docs/backlog.md), and the goals, stack & key
  decisions, principles and assistant design in [`docs/overview.md`](docs/overview.md); the README is
  now a ~45-line landing page (what it is, quick start, documentation links, license). No content was
  lost — it was moved verbatim — and two source doc-comments that referenced "the README's design
  pillars / MVP scenario" were repointed at `docs/overview.md`. The CHANGELOG stays its own file.
- **Relicense from Apache-2.0 to PolyForm Strict License 1.0.0 (000247).** Ahead of making the
  repository public, the placeholder Apache-2.0 license is replaced with **PolyForm Strict 1.0.0** —
  a source-available, non-open-source license: the code may be read, but using, modifying,
  redistributing or commercializing it is not permitted (noncommercial/personal study excepted per the
  license text). `LICENSE` now carries the verbatim PolyForm Strict text plus the licensor copyright;
  a new `NOTICE` records that third-party dependencies remain under their own (permissive) licenses and
  names the plugin-format terms (CLAP first-party; VST3/AU via clap-wrapper + the Steinberg VST3 SDK).
  The workspace `license` field becomes `LicenseRef-PolyForm-Strict-1.0.0` (a valid SPDX custom
  reference; the crates are not published to crates.io). A dependency-license audit confirmed no
  GPL/AGPL obligation in the shipping tree, so the strict license is compatible. README's license
  section and tree are updated.
- **Finish the rebrand in the `web/` demos (000246).** The earlier sweeps covered `.rs/.toml/.md/.yml`
  but the browser demos' HTML and JavaScript were missed, so the previous name lingered in user-facing
  places: the page `<title>`s and `<h1>`, the launcher comments, and an AudioWorklet file under
  `web/audio/` whose filename still carried the old brand's initials. The worklet was renamed to
  `seclab-processor.js` (updating the `fetch(...)` in `web/audio/app.js` and the `web/audio/README.md`
  references) and the remaining strings became `SecLab` in `web/editor/index.html`,
  `web/audio/index.html`, `web/editor/app.js` and the renamed worklet. A full audit finds no trace of
  the previous name anywhere in the tree.
- **Rename the internal crates to the `seclab-*` prefix (000245).** The previous prefix was the old
  brand's initials, so it kept the dropped name alive in every crate. All ten workspace crates are
  renamed — `seclab-core`, `seclab-nodes`, `seclab-project`, `seclab-runtime`, `seclab-engine`,
  `seclab-editor`, `seclab-standalone`, `seclab-plugin`, `seclab-ai`, `seclab-library` — directories,
  package names, `[workspace]` members and `[workspace.dependencies]`, every inter-crate dependency,
  and all Rust paths (`seclab_core`, …) plus the cdylib (`libseclab_plugin`). The CI and release
  workflows move with them (`cargo xtask bundle seclab-plugin`, `cargo test -p seclab-library`), and
  the CLAP/VST3/AU bundle filenames become `seclab-plugin.{clap,vst3,component,app}`. `xtask` keeps its
  name (no brand in it). Mechanical rename only — no behavioural change; the full workspace,
  `assistant-net`, `library` and `gui` builds, tests, clippy and fmt all pass.
- **Adapt `seclab-library` to the drevo 0.2.0 `Properties` API (000244).** The sibling `drevo` checkout
  the optional `library` feature builds against bumped `drevo-core` 0.1.1 → 0.2.0, which reshaped
  `Properties` from a tuple-struct wrapping a `HashMap` into an opaque sorted map: the tuple
  constructor `Properties(map)` and the `.0` field no longer exist. `seclab-library` is migrated to the
  new surface — `Properties::from(map)` (via the provided `From<HashMap<String, Value>>`) at the five
  construction sites, and direct `.properties.get(key)` / `properties[key]` (it now implements
  `Index<&str>`) in place of `.properties.0…` at the read sites, across `src/` and the integration
  tests. Honours the standing rule to adapt `seclab-library` to the current drevo rather than pin an old
  version; the non-blocking `library / drevo` CI job builds and its CRUD/round-trip suite passes
  again. No change to any other crate (drevo is behind the opt-in `library` feature).
- **Rename the project to `SecLab` (000243).** The public-facing name dropped "VST" (a Steinberg
  trademark) in favour of **SecLab** (the author's own music project since 2014). The GitHub repository
  was renamed to `ice1x/SecLab` (old URLs redirect). Renamed across product surfaces: the app/window
  title and the in-editor version label, the plugin's nih-plug `NAME` ("SecLab", what hosts display)
  and `CLAP_ID` (`com.ice1x.seclab`), the plugin struct (now `SecLab`/`SecLabParams`), every
  doc/README/CHANGELOG/CONTRIBUTING mention and GitHub link, crate `description` fields, the
  node-reference header (`docs/nodes.md`), and the CI release-artifact name. **Data/identity relocation
  (safe pre-release, no shipped users):** the OS keychain service and the on-disk modules/settings
  directory (now `…/SecLab/modules`) moved with the brand, so any locally stored dev key or settings
  start fresh under the new name. **Unchanged:** the internal crate names (`seclab-core`, `seclab-ai`,
  …) and the CLAP bundle filename (`seclab-plugin.clap`, derived from the package name), so the
  required clap-validator gate is unaffected. All tests pass under the new strings.
- **The assistant's Submit gate now defers to `send_blocker`, so it agrees with the Settings
  readiness line — including the key check (000242).** The editor's Submit handler hand-rolled a
  *subset* of the readiness rule: it enforced the privacy policy (offline/consent, 000110) and a
  blank model (000237) but **skipped the key check**, on the assumption — stated in a code comment —
  that "a provider is configured, so the key precondition is met." That assumption is wrong: a cloud
  `OpenAiProvider` holds a *key-store handle*, not a key, and reads the key live from the keychain at
  request time, so a provider can be wired with no key stored. The result was a divergence — the
  Settings line showed *"not ready: no API key"* while Submit still spawned a worker that then failed
  with an auth error. Submit now calls `AssistantSettings::send_blocker` (the same single source of
  truth the readiness line uses) and refuses up front with its message (*"cannot send: no API key for
  the selected provider"*, etc.), spawning no worker. **Behavior change:** a key-requiring provider
  with no stored key, previously allowed to try and fail, is now refused before sending. New editor
  test `a_missing_key_blocks_the_send_for_a_cloud_provider`; the flow/privacy/model tests now make
  the state genuinely sendable (a stubbed in-memory key) instead of relying on the old skip.
- **Shared STFT overlap-add engine extracted to `seclab_nodes::stft` (000220).** The `pitch-shifter`
  and `spectral-freeze` nodes each inlined the same short-time-Fourier scaffolding — a Hann-windowed
  analysis FIFO, the per-hop forward FFT, the inverse FFT with constant-overlap-add resynthesis, the
  output FIFO/accumulator shifts and a latency-matched dry delay — differing only in the *spectral
  transform* in the middle. That machinery now lives once in an `Stft` engine (`dry_delay`, `push`,
  `forward`, `synthesize`, `reset`, plus the shared `FFT_SIZE`/`OSAMP`/`STEP_SIZE`/`HALF`/`LATENCY`
  constants and the Hann² COLA normalisation); each node keeps only its `transform` over
  `self.stft.fft_work` and its own per-bin state. Mirrors the biquad-core extraction of 000215. Pure
  internal refactor — no change to either node's public API, registry descriptor, parameters or
  `docs/nodes.md`, and every existing per-node DSP-law test passes unchanged; the engine adds its own
  tests (an identity round-trip reconstructs a tone at unit gain). Future spectral nodes now cost
  only their transform.
- **Shared Direct Form I biquad core extracted to `seclab_nodes::biquad` (000215).** The four RBJ
  cookbook nodes — `filter` (`Biquad`, LP/HP/BP/notch), `shelf-eq`, `peak-eq` and `allpass` — had
  each inlined an identical normalised-coefficient struct, the two-in/two-out delay state, the
  per-sample difference equation and `reset`. That arithmetic now lives once as
  `BiquadCoeffs::normalized` (the single `/a0`) and `BiquadState::step`/`reset`; every node keeps
  only its own cookbook coefficient formula and defers the running to the shared state. Purely
  internal: no change to any node's public API, registry descriptor, parameters or `docs/nodes.md`,
  so all existing per-node DSP-law tests pass unchanged. The core carries its own unit tests,
  including a bit-for-bit (`to_bits`) check that `step` equals a hand-rolled Direct Form I
  recurrence.

### Fixed

- **AU did not register after the VST_bomb → SecLab folder rename.** `cargo xtask bundle-auv2`
  copied "the first `*-build-helper-output/auv2_Info.plist`" it found, and the reused cmake
  build dir still held the pre-rename `vb_plugin_…` one, so the installed `.component` named a
  `vb-plugin` executable it doesn't contain and `auval` reported "didn't find the component".
  xtask now reads only the helper dir of the current output name (one `WRAPPER_OUTPUT_NAME`
  constant also feeds `CLAP_WRAPPER_OUTPUT_NAME`). Also: a cmake build dir whose
  `CMakeCache.txt` was generated for another source path (the repo folder moved) is cleared
  before configuring instead of failing every wrapped build.

- **Library re-port: enforce the unique patch title in `seclab-library`, not drevo (000208).** drevo
  dropped intrinsic title uniqueness (drevo #595: `create_node` now accepts a repeated title), so
  the `library / drevo` CI job went red on `a_duplicate_title_is_rejected`. The library owns the
  "title is the key" invariant, so `import_patch` now checks `get_node_by_title` before any write
  and refuses a taken title with `DrevoError::DuplicateTitle` (the error variant still exists;
  only the automatic enforcement was removed). Adapted to the actual drevo API rather than pinning
  an old drevo checkout. The non-required `library / drevo` job is green again.

### Added

- **Each provider remembers its own endpoint, so a local URL can no longer leak into the cloud
  provider (000241).** Completes what 000238 did for the model, for the other provider-specific
  field. The endpoint override was a single shared value that `select_provider` never touched, so
  setting a custom local URL (e.g. `http://localhost:1234/v1/chat/completions`) and then switching
  to the OpenAI-compatible provider silently pointed the *cloud* call at localhost — a provider
  mismatch of the same class as a stale model. `AssistantSettings` now keeps a per-provider endpoint
  memory (`RememberedEndpoints`, mirroring `RememberedModels`): `select_provider` saves the outgoing
  provider's override and restores the incoming provider's own (`None` → that provider's default
  endpoint), and `set_endpoint` records it against the current provider. Switching back and forth
  returns each provider to its own URL; re-selecting the current provider is a no-op. The memory
  persists in `settings.ron` (field-level `#[serde(default)]`, omitted while still empty), so older
  files load unchanged. Unit-tested in seclab-ai (the per-provider round trip; the save/load persistence
  round trip already covers the new field).
- **The generation token budget is floored at 1, so it can no longer read "ready ✓" and then fail
  (000240).** `max_tokens` is sent to the provider verbatim — it is cloned into the request body of
  both the Anthropic and OpenAI-compatible senders (`"max_tokens": …`) and drives the budget
  accounting — and both APIs reject `max_tokens = 0` (the field must be positive). The Settings panel
  exposes it as a bare `DragValue` with no lower bound, so dragging it to zero produced a request that
  read "ready ✓" and then failed server-side — the same ready-but-fails trap as 000237/000238/000239,
  this time for sampling rather than the model. `AssistantSettings::set_max_tokens` now floors its
  argument at 1, mirroring the way `set_temperature` already clamps its `[0.0, 2.0]` range; only the
  lower bound is clamped because the upper bound is model-dependent, not universal. Unit-tested in
  seclab-ai (zero clamps up to 1 and reaches the sent config; a positive budget is kept as-is).
- **The model identifier is trimmed, so a stray space can no longer read "ready ✓" and then fail
  (000239).** A model id is sent to the provider verbatim — `ProviderConfig.model` is cloned straight
  into the request body (`"model": …`) — but `set_model` stored it raw, while the readiness gate only
  trimmed to test for *emptiness*. So a model entered or pasted as `"qwen2.5-coder:14b "` (a trailing
  space is easy to pick up from a copy-paste or an edited chip) passed the gate as non-blank, read
  "ready ✓", and was then rejected server-side as *model not found* — the same ready-but-fails trap
  that 000237/000238 closed for blank and mismatched models. `AssistantSettings::set_model` now trims
  its input before storing it (in both the live config and the per-provider memory), exactly as
  `store_key` and `set_endpoint` already do, and `AssistantSettings::with` trims a model restored
  from an older `settings.ron`. A whitespace-only value collapses to empty and is reported as
  "no model selected" (000237). Unit-tested in seclab-ai (the trim on set, the trim on restore, and that
  the trimmed value is what persists per provider).
- **Each provider remembers its own model, so switching never carries a mismatched one (000238).**
  Provider model identifiers are not interchangeable — a `claude-…` id means nothing to a local
  Ollama server, and an Ollama tag means nothing to Anthropic — yet selecting a new provider used to
  leave the previous provider's model in place. With consent granted and a keyless local server that
  non-empty but wrong id read as "ready ✓" and then failed at the server with a confusing
  *model not found*. `AssistantSettings` now keeps a per-provider model memory: `select_provider`
  saves the outgoing provider's model and restores the incoming provider's own (blank if none was
  ever chosen for it, which the readiness gate reports as "no model selected" — see 000237), and
  `set_model` records the choice against the current provider. Switching Anthropic → Local → Anthropic
  returns to each provider's own model untouched; re-selecting the current provider is a no-op. The
  memory persists in `settings.ron` (field-level `#[serde(default)]`, omitted while still all-blank),
  so older files load unchanged and the active provider's model is recovered on the first switch.
  Unit-tested in seclab-ai (the per-provider round trip; the save/load persistence round trip already
  covers the new field) and at the editor layer.
- **The readiness check flags a missing model, and the send refuses one (000237).** The keyless
  **local** provider (Ollama/LM Studio/llama.cpp) needs no API key, so once offline mode is off and
  consent is granted the only thing left between it and a request is a chosen model — yet a blank
  model identifier produces a request the server rejects with a confusing error. `seclab_ai::SendBlocker`
  gains a `NoModel` variant and `AssistantSettings::send_blocker` now returns it (after the privacy
  and key gates) when the model identifier is blank, so the Settings readiness line shows
  *"not ready: no model selected"* instead of a green "ready ✓". The editor's assistant Submit
  handler mirrors this: a blank model is refused up front with *"cannot send: no model selected"*,
  spawning no worker and leaving the canvas untouched, rather than letting an empty-model request
  leave the machine. Pure view-model logic, unit-tested in `seclab-ai` (blank blocks a keyless local
  provider; the model gate ranks after the key gate) and at the editor layer (the send guard, and the
  panel's "not ready" branch rendering headlessly).
- **Settings offers the local server's models as one-click picks (000236).** Building on the
  `list_models` capability (000235), the assistant Settings panel now has a **"↻ fetch"** button for
  the local provider: it asks the host to query the configured local server (blank endpoint → Ollama's
  default) and lists the installed models as selectable chips, so the user picks `qwen2.5-coder:14b`
  with a click instead of typing it. The fetched list is held on the editor (`AssistantHost::models`)
  and passed into the panel; a new `SettingsAction::FetchModels` carries the button press back to the
  host, where `EditorApp::fetch_assistant_models` (under `assistant-net`) builds a keyless
  `LocalProvider` and calls `list_models`, reporting the count or the error in the assistant status
  line (without `assistant-net` it just says to rebuild with it). Panel-rendering branches are tested
  headlessly (the picks row with a model list, the fetch row's local-only visibility); the live
  network fetch follows the project's established gated-but-untested pattern for the real socket.
- **The local provider can list its installed models (000235).** `seclab_ai::LocalProvider::list_models`
  queries the local server's `GET /v1/models` endpoint — every OpenAI-compatible server (Ollama, LM
  Studio, llama.cpp) exposes it alongside `/chat/completions` on the same host — and returns the
  installed model identifiers in server order, so a UI can offer them as a picklist instead of making
  the user type `qwen2.5-coder:14b` by hand. The listing URL is derived from the configured chat URL
  by the new pure `seclab_ai::openai::models_url` (replaces the `/chat/completions` suffix with
  `/models`), and the reply is decoded by the new pure `seclab_ai::openai::parse_models_list`
  (`data[].id`; an empty catalog is an empty list, not an error). The listing is keyless by default
  like the rest of the local path, attaching a bearer only when a token is set for a secured gateway.
  To carry a bodyless request the `HttpTransport` seam gains a `get` method (real socket only in the
  `net`-gated `ReqwestTransport`); the whole path is unit-tested offline through the recording
  `MockTransport` — URL derivation, id parsing, error/decode handling, the keyless/bearer header set,
  and an unreachable server surfacing as `Network`. The error-status extraction shared by
  `parse_response` and `parse_models_list` is factored into one `api_error` helper. No Settings-panel
  wiring yet (a model picklist is a follow-up); this is the tested provider capability it will build on.
- **Local-server endpoint presets and provider-aware model hints in Settings (000234).** With the
  local provider selected, the Settings panel now shows one-click **preset buttons** — Ollama / LM
  Studio / llama.cpp — that fill the endpoint field with each backend's default chat-completions URL,
  so the user no longer has to remember `http://localhost:11434/v1/chat/completions`. The presets come
  from a new `seclab_ai::LocalBackend::ALL`, the single list of known local backends (each with its own
  `url()`/`label()`). The model field's placeholder is now provider-appropriate — `e.g.
  qwen2.5-coder:14b` for local, `e.g. gpt-4o-mini` for OpenAI-compatible, `e.g. claude-sonnet-5` for
  Anthropic — so it hints at a valid id for the chosen backend. Pure UI/view-model, no network: tests
  cover `LocalBackend::ALL` (every backend, distinct urls/labels) and the panel rendering the local
  presets row with a blank endpoint.
- **The AI assistant is live in the standalone app — chat + Settings, with persisted choices
  (000233).** Everything the last three steps built (the NL→patch assistant, the Settings
  view-model, `settings.ron` persistence, the local keyless provider) existed only behind the
  `assistant` feature, which no shipping binary turned on — so the panels were unreachable outside
  tests. `seclab-standalone` now builds `seclab-editor` with `assistant-net`, so the assistant chat and the
  provider/model/endpoint/privacy Settings panels render in the real app with the live network
  providers (reqwest) and the OS keychain. Two small `EditorApp` methods close the persistence loop:
  `load_assistant_settings` restores the saved choices from `settings.ron` under the modules dir at
  startup (a missing file keeps the defaults; a corrupt one is reported, not fatal), and the Settings
  panel's "apply / connect" now also saves them (never the key — that stays in the keychain). The
  upshot: a user can open the app, pick provider **local** + model `qwen2.5-coder:14b`, consent, and
  chat to a running Ollama with no key, and the choice is remembered next launch. The plugin keeps
  the editor without the assistant for now (a DAW-embedded network/keychain path is a separate step).
  Test: the settings round-trip through the editor (save under the modules dir → load into a fresh
  app restores provider/model/endpoint/consent).
- **A local, keyless LLM provider is selectable in Settings — run the assistant fully offline on
  Ollama / LM Studio / llama.cpp (000232).** The engine already had a keyless `LocalProvider`
  (000111) that speaks the OpenAI-compatible protocol to a `localhost` server and sends no
  `Authorization` header, but it was unreachable from the product: `ProviderKind` offered only
  `Anthropic` and `OpenAiCompatible`, and the latter's adapter *requires* a BYOK key — so a user
  running `ollama run qwen2.5-coder:14b` could only connect by storing a throwaway key to get past
  the readiness gate. This adds a first-class `ProviderKind::Local`: `AssistantSettings::providers()`
  lists it, `ProviderKind::requires_key()` marks it keyless, and `send_blocker` skips the key check
  for it — a local model is ready once online and consented, with no key at all (offline mode and
  consent still apply). The Settings panel shows the endpoint field for it (blank → Ollama's
  `localhost:11434`) and **hides** the BYOK key controls, since there is no key to manage. In the
  editor, `apply_assistant_settings` routes `Local` to a new `set_assistant_local_endpoint`, which
  wires `LocalProvider::at(url)` (or Ollama's default) over HTTP with no keychain read. The cloud
  providers are unchanged and still require their key. Tests: only `Local` is keyless
  (`requires_key`); a local provider is ready with no key yet still honours offline/consent; a cloud
  provider still blocks on a missing key; and the panel renders the local provider keyless-and-ready
  with an endpoint. Fully offline — no network in the tests.
- **The assistant settings persist to `settings.ron` — keys stay in the keychain (000231).** The
  Settings view-model (`AssistantSettings`: provider, model, token budget, temperature, the
  OpenAI-compatible endpoint override, and the offline/consent privacy policy) was in-memory only, so
  every restart reset the user's provider and model choice back to the defaults. A new `seclab_ai::persist`
  module now reads and writes those choices as a small RON file: `save_settings(dir, &settings)` writes
  `dir/settings.ron` (creating the directory tree), and `load_settings(dir)` reads it back — a **missing**
  file is the normal first-run case and returns the deny-by-default settings, while a **present but
  corrupt** file is surfaced as an error rather than silently reset. The directory is the caller's to
  supply (the apps pass `seclab_editor::user_modules_dir()`, so the file sits beside the user's saved
  modules); taking it as an argument keeps `seclab-ai` free of platform-path logic and of any dependency on
  `seclab-editor`. **No key material is ever written:** `AssistantSettings` holds no key — it reads key
  *presence* from the `KeyStore` live and the secret stays in the OS keychain — so the serialized file
  carries only the non-secret choices, and a test stores a key, saves, and asserts the on-disk bytes
  never contain it. `PrivacySettings` and `AssistantSettings` gain `serde` derives (both
  `#[serde(default)]` so an older or partial file still loads); the unset endpoint is skipped in the
  file. Tests: a round trip preserves every field, an empty directory yields the defaults without
  creating a file, a corrupt file errors, and `save` creates missing parents. Pure filesystem + RON — no
  network, no feature gate.
- **Edits preserve the authored panel, and a hard gate enforces its coherence (000230).** The
  prompt-v2 contract (000229) let the assistant *author* a control panel, but two gaps remained, both
  flagged there as follow-ups. First, `ProjectDoc::to_prompt` — the compact rendering of the *current*
  patch shown to the model when it edits — still emitted only structure (`node … in= out=`, `edge …`),
  so an edit round-trip silently dropped every authored `values`/`widgets`/`panel_pos`/`panel_color`/
  `panel_hidden`: the model never saw the interface it was meant to keep. The node-line grammar
  (prompt header → **v2**) now carries each presentation field as an optional, non-default-only token
  (`values=`, `widgets=`, `pos=`, `color=`, `hidden=`), and `from_prompt` parses them back, so the
  prompt form round-trips the panel exactly while a structure-only patch still renders as terse as
  before. Second, the mandatory validator (`patch_issues`, shared by generate/edit/repair) now runs a
  **panel-coherence** gate alongside grounding and `ProjectDoc::validate`: a widget label must be one
  the panel knows, the per-parameter `widgets`/`values` lists must not outnumber the kind's real
  parameters, every value must sit inside its registry `min..max`, a hidden-control index must address
  a parameter that exists, and `panel_color` must be a `#rrggbb` hex string — so a panel that lies
  about the graph is fed back for repair instead of reaching the canvas. The format's valid-label set
  lives once as `seclab_project::VALID_WIDGET_LABELS` (the validator reads it; a `seclab-editor` test asserts
  its `WidgetKind` enum names exactly the same set, so the two never drift). Tests: prompt text emits
  and round-trips the panel fields and rejects malformed tokens; each coherence rule reports its own
  issue and a correct panel passes; and the retry loop rejects an incoherent panel then recovers.
  Fully offline (`ScriptedProvider`); no network.
- **The assistant authors the control panel, not just the graph (prompt v2, 000229).** The NL→patch
  contract was structure-only: the system prompt, the embedded example, and `ProjectDoc::to_prompt`
  all described only `kind`/`inputs`/`outputs`/`feedback`/`edges`, so a generated patch arrived as a
  bare graph and the player got an auto-gridded default panel the model had no say over. The data
  model already carried the interface (`NodeEntry` holds `values`, `widgets`, `panel_pos`,
  `panel_color`, `panel_hidden`, all optional via serde defaults) and `from_ron` already accepted it —
  only the *contract* was silent. `seclab-ai`'s prompt asset is now `system_v2.md` (`PROMPT_VERSION` → 2)
  with a new **"Designing the interface"** section: it documents each presentation field, lists the
  five valid widget labels (`knob`/`slider`/`fader`/`switch`/`xy-pad`) and when to use each, and the
  output-contract schema now shows the optional fields. The embedded `example_patch.ron` was enriched
  to demonstrate them (parameter values, a `switch` for the discrete waveform, a `knob`/`slider`, two
  `panel_pos` placements and a `panel_color` accent) and is regenerated from the graph API so it stays
  valid. The generate/edit pipeline passes the authored interface through untouched. Tests: the
  preamble documents every interface field and widget label; the example parses, builds a graph, and
  carries the panel data with only valid widget labels; and a scripted reply's `values`/`widgets`/
  `panel_pos`/`panel_color` survive `generate_patch` end to end. Fully offline (`ScriptedProvider`);
  no network. Follow-ups: feed existing `values`/panel back through `to_prompt` so edits preserve the
  interface, and validate panel coherence (widget labels, value ranges, hidden-index bounds) as a hard
  gate.
- **Poly Ensemble patch — the full eight-voice showcase (`examples/poly_ensemble.ron`, 000228).**
  The existing polyphonic patches (Juno-60, Minilogue XD) each bind only four of the voice
  allocator's eight slots, so none of them exercises the whole voice bank. This patch binds all
  `MAX_VOICES` (8): eight independent `voice-in` chains, each a saw `pitch-osc` through an ADSR-gated
  `vca` (bias 0 → silent at rest), summed through a balanced tree of `add` nodes into a master
  `phaser` for a slow string-ensemble swirl (a distinct master voice — Juno-60 uses a chorus,
  Minilogue a reverb). A full eight-note chord lights up every slot at once, which is the proof the
  allocator and the per-voice fan-out scale to the entire bank rather than just a hand of notes.
  Generated from the graph API (ports match the registry), in the example manifest and the editor's
  factory palette ("Poly Ensemble"), with a behaviour test: eight `voice-in` nodes present, silent at
  rest, a single note audible, and an eight-note chord summing to well over twice a single note while
  staying bounded.
- **Korg MS-20 clone patch (`examples/ms20.ron`, 000227).** A factory clone of the Korg MS-20 voice,
  whose signature — not shared by any existing clone — is its **two filters in series**: the audio
  path is VCO1 + VCO2 → mixer → high-pass filter → low-pass filter → VCA (confirmed from Korg's own
  MS-20 spec and signal-flow descriptions — VCO mixer into the HPF, HPF into the LPF, VCA after the
  filters). Built as two `pitch-osc` VCOs (a saw and a slightly detuned square) summed by an `add`
  mixer, then two `vcf` nodes (both 2-pole/12 dB-per-octave like the real MS-20) wired HP → LP, the
  low-pass given a high peak (`q`) and a wide envelope sweep for the aggressive resonant MS-20
  character. One ADSR (EG2) modulates both filter cutoffs and gates the `vca` (bias 0 → silent at
  rest), matching the MS-20's EG2 hard-wiring to the filters and the amp. Generated from the graph
  API (ports match the registry), in the example manifest and the editor's factory palette, with a
  behaviour test: two filters present and in series, silent at rest, audible on a note.
- **Vocoder Choir showcase patch (`examples/vocoder_choir.ron`, 000226).** Demos the `vocoder`
  (000218) as a playable instrument. A self-contained vocoder needs both a carrier and a formant-rich
  modulator, so the patch builds both: the carrier is a 7-voice `supersaw` that tracks the note, and
  the modulator is white `noise` shaped by the `formant` filter into a vowel; the `vocoder` imprints
  that vowel's moving formants onto the supersaw, and an ADSR-gated `vca` (bias 0) makes the patch
  silent at rest. Playing a note sings a bright, vowel-tinted "choir". Generated from the graph API
  (ports match the registry), added to the example manifest and the editor's factory palette, with a
  behaviour test: silent at rest, audible on a note.
- **Spectral Bloom showcase patch (`examples/spectral_bloom.ron`, 000225).** The first factory patch
  built on the spectral family — a note-gated voice that makes `spectral-blur` (000224) audible: a saw
  `pitch-osc` through an ADSR-gated `vca` into `spectral-blur` at a high `amount` (0.97). A held note
  sounds a saw with a smeared attack; on release the blurred spectrum keeps blooming into a soft,
  reverb-like tail instead of cutting off. Generated from the graph API (so its ports match the
  registry exactly), added to the example manifest and the editor's factory palette, with a behaviour
  test: silent at rest, audible on a note once the ~768-frame STFT latency clears (32 × 256 frames).
- **Spectral blur node (`spectral-blur`, 000224).** A one-pole temporal smoothing of the magnitude
  spectrum — the frequency-domain equivalent of blurring an image along the time axis. Each frame
  every bin's analysed magnitude is passed through a one-pole low-pass *across frames*
  (`M'[k] = amount·M'[k] + (1-amount)·|X[k]|`), while the phase is propagated by the phase vocoder
  (each bin's synthesis phase accumulates its measured per-hop advance, exactly as `spectral-freeze`
  does). With `amount = 0` the smoothing is a no-op and the node is a faithful analysis/resynthesis
  round-trip; as `amount → 1` the spectrum changes ever more slowly, so transients smear and a note
  blooms into a long decaying tail after the input stops — a soft, reverb-like "spectral smear".
  Clean tails: when the input goes silent the measured phase advance is meaningless (the bin is
  numerical noise), so each bin's advance is only *updated* from frames whose magnitude is audible
  (> `ADV_EPS`) and otherwise *held* at its last reliable value, so the still-audible smoothed
  magnitude keeps rotating at the last real pitch rather than at garbage — the decay is a clean tone.
  Fourth node built on the shared `seclab_nodes::stft` engine (000220); reuses the `spectral-freeze`
  phase-vocoder structure (`last_phase`/`sum_phase`/`held_adv` per bin) with continuous magnitude
  smoothing in place of a hard freeze gate. Parameters `amount` (0..0.999, the per-hop retention) and
  `mix`; `effect` category; reports `latency_frames`; `set_params` updates live. A processing utility,
  so no factory patch. Unit-tested on the DSP law — `amount = 0` reconstructs the input at unit gain;
  a tone burst followed by silence leaves a clean 440 Hz tail (rms ≫ the no-blur case, dominant over
  1 kHz) that lengthens monotonically with `amount`; plus silence-in/out, verbatim dry mix, bounded
  output and `set_params` clamping; a registry behaviour test confirms the bloomed tail. `docs/nodes.md`
  regenerated 🧪
- **Whisperize node (`whisperize`, 000223).** The phase-vocoder "whisper voice" — the complement of
  `robotize`. Where robotization replaces every bin's phase with a *fixed* value (zero) to impose a
  single pitch, whisperization replaces each bin's phase with a *random* value while keeping its
  magnitude `|X(k)|`. Destroying the phase coherence (between bins and between frames) removes all
  periodic/pitched structure, but because the magnitude spectrum is preserved the formant / timbre
  envelope survives: a sung vowel comes out as the same vowel *whispered* — the resonances are there,
  the pitch is gone. The DAFX (Zölzer) whisperization formula `ft = abs(f)·exp(i·random_phase)`. The
  random phase comes from a seeded xorshift32 PRNG (the same generator and seed as `noise`), so a
  patch renders identically every time and `reset` replays from the seed — determinism is part of
  the node contract. Third node built on the shared `seclab_nodes::stft` engine (000220), memoryless per
  frame apart from the PRNG state. Single `mix` parameter; `effect` category; reports
  `latency_frames`; `set_params` updates live. A processing utility, so no factory patch. Unit-tested
  on the DSP law — a clean 440 Hz tone has tonality (coherent amplitude² / power) ≈1 while the
  whispered output drops to ≈0.0005 (coherence destroyed) with its energy still in the source band
  (≫ the 5 kHz floor); plus determinism/reset-replay, silence-in/out, verbatim dry mix, bounded
  output and `set_params` clamping; a registry behaviour test confirms the tonal collapse.
  `docs/nodes.md` regenerated 🧪
- **Robotize node (`robotize`, 000222).** The classic phase-vocoder "robot voice": each short-time
  frame keeps its magnitude spectrum `|X(k)|` and discards the measured phase, so every resynthesised
  grain is identical in phase and the overlap-add becomes a train of identical pulses spaced one hop
  apart. That imposes a constant period of `STEP_SIZE` samples on the output — the pitch collapses to
  `sample_rate / STEP_SIZE` (≈187.5 Hz at 48 kHz) and its harmonics **regardless of the input pitch**,
  while the magnitude spectrum (timbre/formant envelope) is preserved: a monotone, buzzy robot version
  of the source. Follows the DAFX (Zölzer) robotization formula (`r = abs(f)`); the reference
  `fftshift` that centres the zero-phase pulse under the Hann taper is folded into the frequency
  domain as the `(-1)^k` half-frame shift, since the shared engine applies no shift. Second node built
  on the shared `seclab_nodes::stft` engine (000220) and memoryless per frame like `spectral-gate` — one
  short per-frame transform, no phase accumulation. Single `mix` parameter; `effect` category; reports
  `latency_frames`; `set_params` updates live. A processing utility, so no factory patch. Unit-tested
  on the DSP law — the robotised output's autocorrelation at lag `STEP_SIZE` is ≈1 (periodic at the
  hop) while the dry tone is not, and a different input pitch robotises to the same hop period — plus
  silence-in/silence-out, verbatim dry mix, audible-and-bounded level and `set_params` clamping; a
  registry behaviour test confirms the fixed hop period. `docs/nodes.md` regenerated 🧪
- **Spectral gate node (`spectral-gate`, 000221).** A frequency-domain noise gate: where a
  time-domain gate opens or closes on the whole signal's level, this makes the decision **per
  frequency bin**. Each short-time frame it finds the loudest bin and keeps only the bins within
  `threshold_db` of that peak, zeroing the rest — so a steady tone over a hiss floor comes out clean
  (the tone's bins survive, the broadband hiss between partials is gated), and pushed harder it
  strips a sound to its strongest partials. The threshold is relative to the per-frame peak, so it
  tracks level automatically. First node built on the shared `seclab_nodes::stft` engine extracted in
  000220 — the whole node is one ~15-line per-frame transform (keep the surviving bins' analysed
  complex value, zero the rest), no phase state. Parameters `threshold_db` (−120..0) and `mix`;
  `effect` category; reports `latency_frames`; `set_params` updates live. A processing utility, so
  no factory patch. Unit-tested: a near-open gate reconstructs the input, a −40 dB partial is gated
  at a −30 dB threshold and returns at −50 dB, silence stays silent, a dry mix is verbatim, output
  bounded; a registry behaviour test confirms the partial is gated. `docs/nodes.md` regenerated 🧪
- **Spectral freeze node (`spectral-freeze`, 000219).** An STFT effect that captures the current
  short-time spectrum and sustains it indefinitely — an instant of sound becomes an endless,
  shimmering pad. While its `freeze` control input is low it resynthesises the input faithfully (a
  near-passthrough); while `freeze` is high it holds the last analysed magnitude spectrum and keeps
  advancing each bin's phase by its captured per-hop increment, so the drone keeps ringing even if
  the input falls silent, and ignores later input until released. Reuses the same STFT overlap-add
  engine as the pitch shifter (Hann-windowed frames, forward FFT, per-bin phase tracking, inverse
  FFT, overlap-add) on the shared `seclab_nodes::fft` radix-2 transform: each hop the magnitude and raw
  inter-hop phase advance are captured into the held spectrum unless frozen, and the synthesis phase
  always accumulates the held advance (so unfrozen it telescopes back to the true phase = faithful
  reconstruction, frozen it rotates the held magnitudes at their captured pitch). Input 0 audio,
  input 1 `freeze` control (≥0.5 freezes), parameter `mix` (dry → resynthesised); `effect` category;
  reports `latency_frames`; `set_params` updates live. Unit-tested for faithful unfrozen
  reconstruction, a frozen tone sustaining through silence, a freeze ignoring later input, a
  verbatim dry mix, silence, and bounded output; a registry behaviour test drives the freeze
  control. `docs/nodes.md` regenerated 🧪
- **Channel vocoder node (`vocoder`, 000218).** The classic "robot voice": a two-input effect that
  imprints the moment-to-moment spectral envelope of a **modulator** (input 1, typically a voice)
  onto a **carrier** (input 0, typically a synth). The modulator is split into a bank of band-pass
  filters, each band's level is tracked by an envelope follower, and the carrier is split by the
  **same** bank with each carrier band multiplied by its modulator band's envelope before the bands
  are summed — so a sustained synth "speaks" the modulator. 16 log-spaced constant-Q bands from
  80 Hz to 7 kHz (the band count follows the Moog 16-channel vocoder; log spacing matches pitch
  perception, as in the MFOS design), each an RBJ band-pass biquad run on the shared
  `seclab_nodes::biquad` core; the per-band Q is derived from the band spacing so the bands tile. Reuses
  the Direct Form I core extracted in 000215. Parameters `release_ms` (envelope follower smoothing,
  1..500) and `mix` (dry carrier → vocoded); `effect` category; `set_params` updates live. Like the
  EQ/dynamics nodes it is a processing utility (two audio inputs), so it ships without a factory
  "instrument" patch. Unit-tested for the vocoder law (a flat carrier takes the modulator's band;
  moving the modulator band moves the output band), silence gating from either input, a verbatim
  dry mix, log-spaced centres, and bounded output; a registry behaviour test drives it with two
  inputs. Primary sources: Wikipedia "Vocoder", Moog 16-channel (50–5080 Hz), MFOS 12-channel band
  table. `docs/nodes.md` regenerated 🧪
- **Showcase patch for the pitch shifter — Octave Stack (000217).** The new `pitch-shifter` now
  ships as a note-gated factory instrument so it is playable from the palette, not just wireable:
  **Octave Stack** (`examples/octave_stack.ron`) is a 220 Hz saw run through `pitch-shifter` at
  +12 semitones with a 50 % dry/wet `mix`, so the fundamental and its octave sound together for a
  thick, bright lead — the shifter's own `mix` gives the layered octave in a single node (no
  splitter/mixer), and its latency-matched dry path keeps the two layers time-aligned. In the
  example manifest + factory palette with a silent-at-rest / audible-on-note behavioural test (the
  on-note window is widened to clear the vocoder's STFT latency).
- **Phase-vocoder pitch shifter node (`pitch-shifter`, 000216).** Transposes the input up or down
  **without** changing its speed — the complement to `freq-shifter` (which adds a constant Hz to
  every partial and so goes inharmonic): a pitch shifter *multiplies* each partial's frequency by a
  ratio, so harmonics stay integer multiples and the tone keeps its character an octave away. The
  method is Stephan M. Bernsee's canonical STFT `smbPitchShift`: overlapping Hann-windowed frames
  are FFT'd, each bin's *true* frequency is recovered from the inter-frame phase advance, the
  magnitudes and true frequencies are moved to bins scaled by the pitch ratio, the per-bin phase is
  re-accumulated, and an inverse FFT + overlap-add resynthesise the signal (bins past Nyquist are
  dropped, so aliasing is handled in the frequency domain). Parameters `semitones` (±12 = ±1
  octave) and `mix`; the dry path is delayed by the vocoder latency so a dry/wet blend stays
  time-aligned. `effect` category; reports `latency_frames`; `set_params` updates live. Because the
  project keeps no FFT dependency, this ships a self-contained in-place radix-2 FFT
  (`seclab_nodes::fft`) verified against a naïve DFT. Primary source: Bernsee, "Pitch Shifting Using
  the Fourier Transform" + `smbPitchShift.cpp` (Wide Open License). Unit-tested for unit-gain
  reconstruction at ratio 1, octave-up/down transposition (energy at 2×/½× the input), a
  pitch-preserving dry mix, silence, and bounded output; `docs/nodes.md` regenerated 🧪
- **Showcase patches for the new effect nodes — Flanged Sweep & Metallic Shift (000214).** The two
  most audibly-demonstrable nodes added this cycle now ship as note-gated factory instruments, so
  a node nobody plays is no longer half-done: **Flanged Sweep** (`examples/flanged_sweep.ron`) — a
  110 Hz saw through the self-sweeping `flanger` (slow deep resonant sweep) into a gated VCA; and
  **Metallic Shift** (`examples/metallic_shift.ron`) — a 220 Hz saw through the `freq-shifter`
  (+250 Hz, full wet) for an inharmonic, bell-like voice. Both registered in the example manifest +
  factory palette with silent-at-rest / audible-on-note behavioural tests. (The EQ/dynamics/allpass
  nodes stay processing utilities — a note-gated "instrument" patch for them would be contrived.)
- **Frequency shifter node (`freq-shifter`, 000213).** A single-sideband (Bode) shifter that
  adds a constant `shift_hz` to every partial — distinct from a pitch shifter (which multiplies by
  a ratio, keeping harmonics integer) and a ring modulator (which keeps both sum and difference
  sidebands). Harmonics become inharmonic, so the sound turns metallic and feedback patches drift
  endlessly. Implemented by forming the analytic signal with an FIR Hilbert transformer (ideal
  `h[n] = 2/(πn)` for odd `n`, Blackman-windowed, 65 taps, group delay 32), rotating it by a
  complex exponential and taking the real part (`y = x·cos − H{x}·sin`); the dry path is delayed
  to match the Hilbert latency so `mix` and `shift_hz = 0` stay phase-aligned. Positive shifts up,
  negative down. Primary sources: Scilab `hilb`, Reilly/Frazer/Boashash 1994. Parameters
  `shift_hz` (−2000..2000) / `mix`, `effect` category. Unit tests verify the zero-shift latency
  passthrough, up/down shift (spectral energy moves to `f ± shift`), **single-sideband mirror
  suppression** (the opposite sideband is ≥20 dB down — proving it is not a ring modulator), the
  dry `mix = 0` path and bounded output; `docs/nodes.md` regenerated.
- **Allpass filter node (`allpass`, 000212).** Unity magnitude at every frequency, only the phase
  is shaped — the building block of phasers (a swept chain of allpass stages), Schroeder reverbs
  and fractional-delay/dispersion effects, now a first-class node (the `phaser` already used
  allpass sections internally). RBJ Audio EQ Cookbook APF biquad (primary source: the W3C/WebAudio
  copy), Direct Form I; because the numerator mirrors the denominator (`b = {a2, a1, a0}`) the
  magnitude is exactly unity at all frequencies, and at the centre frequency the phase is −180° so
  a settled tone there comes out inverted. Parameters `freq_hz` (where the phase swings through
  −180°) and `q` (sharpness), `filter` category. Unit tests verify flat magnitude across the
  spectrum, the centre-frequency inversion, non-passthrough off-centre with preserved level, and
  bounded output; `docs/nodes.md` regenerated.
- **Peaking (bell) EQ node (`peak-eq`, 000211).** A resonant boost or cut of one bell-shaped band
  around a centre frequency, the parametric mid that completes a basic EQ alongside the low/high
  `shelf-eq`. Distinct from `biquad`'s notch (which removes a band outright) — this shapes it by a
  set `gain_db`, with `q` setting the bandwidth. RBJ Audio EQ Cookbook peakingEQ coefficients
  (primary source: the W3C/WebAudio copy), Direct Form I. At `gain_db = 0` it is an exact
  passthrough (`H(z) = 1`); DC and Nyquist always pass at unity (only the band is shaped) and the
  magnitude at the centre is exactly `A² = 10^(gain_db/20)`. Parameters `freq_hz` / `q` /
  `gain_db`, `filter` category. Unit tests verify the 0 dB passthrough, the A² centre boost and
  cut, far-from-centre unity, the `q`-narrower-band behaviour and bounded output; `docs/nodes.md`
  regenerated.
- **Downward expander node (`expander`, 000210).** The mirror of `compressor`: a feed-forward
  dynamics processor that pushes the quiet parts quieter, widening dynamic range (hiss, bleed and
  note tails fall away). Unlike `gate`'s hard open/shut, the attenuation grows smoothly with
  `ratio` — each dB the input sits below `threshold_db` costs `ratio` dB of output, so `ratio = 1`
  is transparent — and `range_db` floors how far the gain can drop so it never fully mutes. Static
  curve (dB) `output = T + R·(x − T)` below threshold, applied gain `(R − 1)·(x − T)`; verified
  against primary sources (MathWorks `expander`, DSP Concepts `DownwardExpanderCore`). Parameters
  `threshold_db` / `ratio` / `attack_ms` / `release_ms` / `range_db`, shared peak-detector idiom
  with `compressor`. Registered in the `dynamics` category (next to `gate`/`limiter`); unit tests
  cover above-threshold passthrough, the ratio-correct attenuation below threshold, deeper-below →
  more expansion, the `range_db` floor, `ratio = 1` transparency and bounded output.
  `docs/nodes.md` regenerated.
- **Shelving EQ node (`shelf-eq`, 000209).** A low- or high-shelf biquad that boosts or cuts one
  end of the spectrum by a fixed `gain_db`, leaving the other end at unity — the bass/treble
  controls of a mixing desk, distinct from `biquad`'s band-removing low-/high-pass and `tone`'s
  single tilt. Parameters `mode` (0 = low shelf, 1 = high shelf), `freq_hz` (corner), `gain_db`
  (−24..24). Coefficients are the RBJ Audio EQ Cookbook shelving biquads (primary source: the
  W3C/WebAudio copy) at a fixed maximally-flat slope `S = 1`, run in Direct Form I; at `gain_db = 0`
  the filter is an exact passthrough (`H(z) = 1`). Unit tests verify the 0 dB passthrough, the
  A² = 10^(dB/20) DC gain of a low-shelf boost/cut, that a high shelf leaves DC at unity, the
  treble lift of a high shelf, and bounded output. Registered in the `filter` category;
  `docs/nodes.md` regenerated from the registry.
- **Flanger effect node (`flanger`, 000207).** A short LFO-modulated delay (~1 ms base, swept a
  few ms) summed with the dry signal to form a sweeping comb filter, plus `feedback`
  (regeneration, `-0.95..=0.95`) that sharpens the notches into the classic resonant, metallic
  flange — negative feedback inverts the reflection for a hollower character. Distinct from the
  existing `chorus`, whose longer (~12 ms) delay and absent feedback give a gentle detune rather
  than a resonant sweep. Parameters `rate_hz` / `depth_ms` / `feedback` / `mix`; registered in the
  `effect` category with unit tests covering dry passthrough, the delayed-tap onset, feedback
  lengthening the decay tail, and bounded output under clamped high feedback. Ranges follow common
  flanger implementations (primary sources: Ableton `abl.dsp.flanger~`, LADSPA dj-flanger,
  Microsoft DirectX flanger). `docs/nodes.md` regenerated from the registry.
- **Three more showcase patches — resonator, bitcrusher, sample-hold (000206).** Completing the
  undemoed-node audit, note-gated and registered in the example manifest + factory palette with
  behavioural tests: **Struck Resonator** (`examples/resonator_pluck.ron`) — a short noise burst
  (gated by a fast `ad` envelope) excites a pitched `resonator` that rings; **Lo-Fi Crush**
  (`examples/lofi_crush.ron`) — a saw through the `bitcrusher` (4-bit, ÷8) and a tame low-pass;
  **Random Steps** (`examples/random_steps.ron`) — a `clock` samples a fast free-running LFO
  through `sample-hold` into a stepped, pseudo-random `ladder` cutoff (the classic sci-fi burble).
- **Three more showcase patches for undemoed nodes (000205).** Continuing the 000204 audit, one
  patch each for three expressive nodes no patch played, note-gated and registered in the example
  manifest + factory palette with behavioural tests: **Granular Cloud** (`examples/granular_cloud.ron`)
  — a saw granulated by `granular`, a slow LFO scanning the grain position (tuned to a short
  read-back delay so the cloud blooms within a few hundred ms rather than seconds); **West-Coast
  Fold** (`examples/west_coast_fold.ron`) — a triangle through the `wavefolder` into a gentle
  `ladder`; **Ring Bell** (`examples/ring_bell.ron`) — a sine `ring-mod`-ulated by a fixed 200 Hz
  carrier for inharmonic bell partials, with a plucky decay envelope.
- **Three showcase patches for previously-undemoed nodes (000204).** An audit found several
  expressive DSP nodes that no example or factory patch actually played — invisible in the
  palette despite being implemented and unit-tested. Added one patch each, note-gated and
  silent-until-note, registered in both the plugin example manifest and the editor factory
  palette, each with a behavioural test (contains the target node, silent at rest, sounds on a
  note): **Plucked String** (`examples/pluck_string.ron`) — the `karplus` Karplus–Strong physical
  model gated per note into a reverb; **Sync Lead** (`examples/sync_lead.ron`) — a `hard-sync`
  oscillator through an envelope-swept `ladder`; **Vowel Pad** (`examples/vowel_pad.ron`) — a saw
  through the `formant` vowel filter whose vowel a slow LFO morphs a→e→i→o→u.
- **Factory patch — Wavetable Pad (`examples/wavetable_pad.ron`, 000203).** The first instrument
  that actually plays the `wavetable` node (added in 000171 with only unit tests — no patch used
  it). Two wavetable oscillators (one up-detuned ~10 cents through a control-rate pitch scale)
  → gentle ladder low-pass → note-gated VCA with a slow pad envelope, a slow LFO sweeping the
  `position` morph (the wavetable's signature timbral movement), then chorus + reverb. A digital
  timbre among the analog clones; silent-until-note, loadable from the editor's factory palette
  as "Wavetable Pad". Added to the plugin example manifest and the factory palette with a
  behavioural test (two wavetable nodes, silent at rest, blooms once the slow envelope opens).

- **Factory patch (`seclab-engine`) / Minitaur — LFO → pitch destination (000202).** The real Moog
  Minitaur LFO has **two** independent destinations, each with its own amount knob — **VCO LFO
  AMOUNT** (pitch, for vibrato) and **VCF LFO AMOUNT** (cutoff) — per Moog's Minitaur manual.
  `minitaur_patch()` previously wired only the cutoff leg (000167). It now fans the one LFO out
  to a second control-rate depth+mixer (`cv-attenuvert → cv-add`) summed into the glided note
  frequency feeding both VCOs. The **pitch depth ships at 0** (no vibrato), so the factory bass
  is byte-for-byte unchanged in sound; the routing simply gives the panel a working VCO LFO
  AMOUNT knob, matching the hardware. The Minitaur voice grows from 14 to 16 nodes (a second
  `cv-attenuvert` + `cv-add`); `examples/minitaur.ron` regenerated from the builder. Brings the
  code up to its own spec in [docs/synths/minitaur.md](docs/synths/minitaur.md).

### Changed

- **Library (`seclab-library`)** — **track drevo's KV-handle removal (epic #444).** drevo deleted
  its legacy in-memory KV `Drevo` engine and the whole `drevo::db` module (drevo #517), on top
  of the earlier redb removal. Its WAL-native **`drevo::native_service::NativeService`** is now
  the store of record, exposing the same graph CRUD as explicit "parity with `Drevo`" methods.
  This turned the (non-required) `library / drevo` CI job red — `seclab-library` still referenced
  `drevo::db::Drevo::open_in_memory()`. Re-ported the whole storage seam onto `NativeService`:
  `Library` now holds a `NativeService` opened with `NativeService::in_memory()`; the calls
  whose drevo return types changed were adapted — `neighbors` / `search_fts` /
  `get_node_by_title` now return plain values (not `Result`), and `get_node` now returns
  `Result<Node>` (a `NodeNotFound` error, not `Ok(None)`); the file backup helpers wrap
  `export_json` / `import_json` with `std::fs` (I/O → `DrevoError::Io`). No public `seclab-library`
  API changed; the `library` feature stays off by default, so the required workspace gates are
  untouched. Honors the standing rule to adapt SecLab to the current drevo, never to pin an
  old drevo branch.
- **Factory patch (`seclab-engine`) / Minitaur** — the two VCOs now **hide `base_hz` from the
  panel**. `base_hz` is a `pitch-osc` resting-only fallback (the frequency held when no note
  plays); a note-gated voice always tracks the played pitch, so the knob did nothing on the
  panel — and the real Minitaur has no per-oscillator base-frequency control (pitch = note +
  VCO2 FREQ + fine tune). `minitaur_patch()` marks param index 1 hidden on both oscillators
  (`NodeEntry::panel_hidden`), so a fresh Minitaur panel shows only real controls (waveform,
  detune); `base_hz` stays editable in the structure inspector. Existing saved patches keep
  their layout — reload the factory patch (or uncheck "on panel" in the inspector) to pick it
  up.
- **Library (`seclab-library`)** — **track drevo's redb-backend removal.** drevo retired its redb
  on-disk backend (drevo epic #444), so `drevo::db::Drevo::open`, `Drevo::migrate` and
  `MigrationDirection` no longer exist and the embedded `Drevo` handle is **in-memory only**.
  This left the whole SecLab workspace unable to resolve (Cargo resolves an optional
  path-dependency's manifest even when its feature is off), which turned **every** required CI
  check red — `seclab-library`'s `drevo` dependency requested the now-missing `redb-backend`
  feature. Adapted `seclab-library` to the current drevo: dropped the `redb-backend` feature
  request, removed the unused on-disk `Library::open(path)` and `Library::migrate(...)` (both
  backed by the removed redb API; no caller in the tree used them — every construction is
  `open_in_memory`), and kept the in-memory store plus JSON export/import as the portable
  backup path. Durable persistence would now go through drevo's separate WAL-backed
  `native_service::NativeService` — future work. `cargo test -p seclab-library --features library`
  is green.
- **Factory patch / default synth (`seclab-engine`)** — the **Moog Minitaur** clone is now a
  **faithful two-VCO voice**. It previously carried **three** oscillators ("two saws plus a
  square sub"), but the real Minitaur has **exactly two VCOs** (VCO1 + VCO2, each saw or
  square; the mixer is a VCO1/VCO2 balance) — there is **no separate sub oscillator**
  (confirmed against Moog's Minitaur / Minitaur Editor manuals). `minitaur_patch()` — which is
  also the plugin's **default patch** and the generator for `examples/minitaur.ron` — now
  builds **VCO1 (saw, unison) + VCO2 (square, one octave down)** through a two-channel
  attenuvert mixer; the octave-down VCO2 reproduces the same fat low end honestly. The
  ladder / two-envelope / LFO / glide topology and the silent-until-a-note behaviour are
  unchanged. See `docs/synths/minitaur.md`.

### Added

- **Editor (`seclab-editor`)** — **choose what the panel exposes, from the structure** (Reaktor-style).
  The inspector now lists, per parameter, a **“on panel”** checkbox next to the control-type picker,
  so you pick in the structure which controls the panel shows and which it hides — the inspector
  always lists every parameter, the panel shows only the visible ones (hiding a module's last visible
  control removes the module from the panel). Visibility is presentational (no audio revision) and is
  stored sparsely in the project (`NodeEntry::panel_hidden` = the hidden indices; all-visible stores
  nothing, and older documents load with every control shown). New `PatchView::set_panel_visible` and
  `ParamSlot::panel_visible`; verified in the browser/WASM build.
- **Editor (`seclab-editor`)** — a Reaktor-style **Edit / Use split** on the Panel surface. The panel
  used to conflate building and playing — you could drag a module and turn a knob in the same view.
  Now an **“edit UI”** toggle in the toolbar (shown on the Panel surface) switches between two modes:
  in **Use** (the default, so a plugin loads ready to play) the controls are live and the layout is
  locked so a stray drag can't rearrange it; in **Edit** the controls are drawn inert (disabled) so
  laying out the panel can't change the sound and module titles drag to arrange. The panel is
  **layout-only**: a control's type, its “on panel” visibility, and the module's accent colour are
  all set in the structure inspector (Reaktor-style), not on the panel. New `EditorApp::panel_mode` /
  `set_panel_mode` / `panel_layout_editable` and the `PanelMode` enum; verified in the browser/WASM
  build (mode toggle, inert-vs-live controls, locked layout).

### Fixed

- **Editor (`seclab-editor`)** — **dragging a module to arrange it in Panel edit mode now works.** Edit
  mode looked dead: grabbing a module's title barely nudged it and then it froze. An un-placed module
  renders in the wrapping flow (egui's Background layer), but the first drag frame *places* it, and it
  then re-renders inside a floating `Area` (a Middle layer). egui forbids a widget id from crossing
  layers, so a drag tracked through the title's own response was dropped the instant the module
  migrated. The drag is now driven centrally from the global pointer (a new `panel_drag` grab state):
  the title only *starts* the gesture, so the move survives the flow→Area handoff. The panel's
  scroll area also no longer drag-scrolls (a background drag could steal a title's grab). Covered by a
  new full egui-driven interaction test (multi-frame pointer drag across the handoff) and verified in
  the browser/WASM build.
- **Editor (`seclab-editor`)** — a **right-click on a panel knob no longer moves its value**. The custom
  knob reacted to any drag; with the panel's right-click now reserved for the control-type menu (and
  absent in Use mode), a secondary click on a live knob jumped its value. The knob now turns only on
  a **primary (left) drag** (`dragged_by(PointerButton::Primary)`).

### Changed

- **DSP (`seclab-nodes`) / filter (`vcf`)** — the same **exponential (per-octave)** cutoff-modulation
  fix applied to the ladder now covers the multi-mode biquad `vcf`: its control parameter
  `amount_hz` becomes **`amount_oct`** (octaves of swing per unit CV, bi-polar −8…+8, default 3), so
  `cutoff = clamp(base_hz · 2^(amount_oct · cv))`. This makes every filter's cutoff modulation
  consistent (ladder + vcf + vco all speak octaves) and even across the range, and retires the last
  use of `amount_hz`. **Breaking (patch format):** the 4th `vcf` value is now octaves; the two factory
  presets with an explicit `vcf` amount (`auto_wah`, `neutron`) were migrated to preserve their
  envelope-peak cutoff.
- **DSP (`seclab-nodes`) / filter (`ladder`)** — the ladder's cutoff modulation is now **exponential
  (per-octave)** instead of linear in Hz. The control-input parameter `amount_hz` (Hz of swing per
  unit CV) is replaced by **`amount_oct`** (octaves of swing per unit CV, bi-polar −8…+8, default 3),
  so `cutoff = clamp(base_hz · 2^(amount_oct · cv))`. This matches how real Moog ladders work — the
  panel control on the **Minitaur** and **Grandmother** is a bi-polar, unit-less **"Envelope Amount"**
  (negative reverses the sweep), and the envelope reaches the cutoff through the filter's exponential
  (~1 V/octave) converter — so a fixed amount moves the cutoff by a fixed number of octaves and sounds
  even across the range instead of collapsing at the low end. It also aligns the ladder with the
  existing `vco` `amount_oct` law. **Breaking (patch format):** the third ladder value is now octaves;
  the built-in default patch and every factory `examples/*.ron` preset were migrated (each amount
  converted to preserve its envelope-peak cutoff, `oct = log2(clamp(base+amount,20,20000)/base)`).
  Hand-saved patches from before will read their old Hz number as octaves for that one knob and clamp
  wide open until re-dialed. Sources: Moog Minitaur & Grandmother manuals (Filter → Envelope Amount).
- **Editor (`seclab-editor`)** — control precision. Time (`_s`, `_ms`) and frequency (`_hz`) sliders
  and faders now read on a **logarithmic** scale (`widgets::param_is_log`), so the musically useful
  low end has real travel: on a linear 0–5 s decay fader, 0.03 s and 0.15 s were a couple of pixels
  apart and unreachable; on the log scale a small drag moves cleanly between them (verified in the
  browser/WASM build). Levels (`sustain`, `resonance`), gains (`_db`) and bipolar ranges
  (`detune_semitones`) stay linear. Knobs got a longer full-sweep travel (`KNOB_RANGE_PX` 200 → 320)
  for finer control, and holding **Shift** while turning a knob trims at a quarter speed
  (`KNOB_FINE_FACTOR`). Logarithmic faders/sliders whose range starts at zero (envelope times) now
  set a 1 ms floor (`widgets::LOG_SMALLEST_POSITIVE`): egui's `1e-6` default handed the bottom
  ~45 % of the travel to sub-millisecond times nobody dials and snapped a downward drag to `0.000`
  (the "adsr decay won't leave zero" complaint); with the floor the bottom reaches ~1 ms and small
  decays like 0.01–0.1 s are easy to grab (verified in the browser/WASM build — a drag near the
  bottom lands 0.003 s → 0.010 s cleanly instead of collapsing to zero).
- **Editor (`seclab-editor`)** — frequency/time **knobs** now read logarithmically too
  (`widgets::log_normalize` / `log_denormalize`), matching their faders. A 200 Hz ladder cutoff sat
  pinned to the far-left minimum on a linear knob (0.9 % of the sweep) even though the filter was
  wide open; on the log scale it sits ~a third of the way round, where it belongs. Bipolar ranges
  (`amount_oct`, min < 0) stay linear. Verified in the browser/WASM build.
- **Release** — the workspace version now bumps every merge (starting **0.0.2**) so the on-screen
  version moves build to build, instead of staying frozen at `0.0.1` between releases.

### Added

- **Editor (`seclab-editor`)** — a **build stamp** next to the version in the toolbar: the short git
  SHA (with a `+` when the working tree is dirty) and the commit date, baked in at compile time by a
  dependency-free `build.rs`. The crate version is frozen at `0.0.1` pre-1.0 and never moves between
  changes, so it could not tell two builds apart — the SHA does, confirming at a glance that a
  freshly-installed bundle is the one actually running. Falls back to `unknown` off a git checkout.
- **Editor (`seclab-editor`)** — the **Panel** view is now a rack of titled modules instead of a
  flat list of sliders. `EditorApp::panel_modules` groups the controls by node (one framed block
  per param-bearing node), numbering repeated kinds (`pitch-osc 1/2/3`) while leaving once-only
  kinds bare, and each module renders its parameters as rotary knobs live-bound through
  `set_param`. First step of Epic 15's interface constructor.
- **Editor (`seclab-editor`)** — panel controls now honor each parameter's **widget type** (knob /
  slider / switch), and **right-clicking a control** switches its type in place. `PanelBinding`
  carries the `widget`, so the panel and the inspector stay in lock-step.
- **Editor (`seclab-editor`)** — panel modules are **draggable**: grab a module's title bar to place
  it anywhere; unplaced modules flow in a wrapping layout. Placement is view-only
  (`PatchView::set_panel_position`) and does not rebuild the engine. Un-placed modules lay out in a
  real wrapping flow (egui measures each block's height, so tall modules never overlap the row
  below); dragging a module's title lifts it out of the flow into a free-positioned layer.
- **Project (`seclab-project`) / Editor (`seclab-editor`)** — the panel layout is **saved with the
  project**: `NodeEntry` gained optional `panel_pos` and `widgets` fields (both omitted when
  unset, so old documents still load and the format stays version 1), and the editor writes them
  in `to_doc` / restores them in `apply_doc`. A saved project reopens with its dragged module
  positions and chosen control types intact.
- **Plugin (`seclab-plugin`)** — in-window edits are now saved into the **DAW project state**. The
  plugin re-serializes the live document into its host state on every edit (not just at load), so
  a rearranged/retyped panel — and any other in-window change — survives a project save/reopen.
  View-only edits (panel placement, control type) bump a new `PatchView::view_revision` and
  re-persist without rebuilding the audio engine.
- **Editor (`seclab-editor`) / Project (`seclab-project`)** — panel modules can be given an **accent
  colour** (right-click a module's title). The accent frames the module and tints its title, and
  is saved with the patch via a new optional `NodeEntry.panel_color` (`#rrggbb`) field.
- **Editor (`seclab-editor`)** — a new **vertical fader** control type (`WidgetKind::Fader`), offered
  in the right-click menu and rendered by the panel and the inspector. Envelope segments (`*_s`
  times, `sustain`) now default to a fader, so an ADSR reads as a fader stack rather than a row of
  dials. The choice persists with the patch.

- **Plugin (`seclab-plugin`)** — the plugin window is **resizable** again: a drag corner
  (`ResizableWindow`) lets you size the editor, using nih-plug's implemented `request_resize`
  path. The editor now draws inside the window's `ui` (`EditorApp::render_inside`, `show_inside`
  panels), fixing the layout clash that blacked out the earlier attempt. Host-frame-drag resize
  stays blocked (nih-plug's `ext_gui_set_size` is still a TODO); this is the plugin-initiated
  path other nih-plug plugins use.

### Fixed

- **Library (`seclab-editor` / `seclab-plugin` / `seclab-standalone`)** — the library browser now reads and
  writes saved macro modules in a **stable per-user folder** instead of a relative `modules` path.
  The relative default resolves against the process working directory, which in a plugin is the
  host DAW's — so the browser could never find the user's saved modules and exports landed in an
  unpredictable spot. `module::user_modules_dir()` resolves the platform data folder
  (`~/Library/Application Support/SecLab/modules` on macOS, `%APPDATA%\SecLab\modules` on
  Windows, `$XDG_DATA_HOME`/`~/.local/share/SecLab/modules` elsewhere; relative fallback on WASM),
  and both the plugin and the standalone app point the editor at it via the new
  `EditorApp::set_modules_dir`, so a macro saved in one is browsable in the other.
- **Editor (`seclab-editor`)** — the Panel view no longer clips wide modules off the right edge.
  Modules are not uniform width — a four-fader `adsr` is far wider than a one-knob `glide` — so
  laying them out as a fixed number of equal columns overflowed a row of wide modules and cut off
  the last one (the `lfo`'s later controls vanished). The panel now estimates each module's width
  from its control count (`module_est_width`) and greedily packs rows that fit the available width
  (`pack_row_counts`), so a row wraps before it runs off the edge and every control stays visible.
  Verified in the browser (WASM) at 760 px and 1200 px — the `lfo`'s five controls render in full
  at both widths.
- **Plugin window (`seclab-plugin`)** — reverted the drag-corner resize (000191). On the AU surface
  the `ResizableWindow` path left the plugin **unclickable** after the drag was released: the host
  grew the window frame but the clap-wrapper→baseview egui surface did not follow, so input
  hit-testing desynced and the window went dead. That resize path is outside our layout and has no
  headless test to catch the regression, so we no longer ship it. The window returns to its working
  fixed size; the harmless `render_inside` refactor stays (standalone/browser render through it).
- **Editor (`seclab-editor`)** — the Panel view no longer hides most modules. `horizontal_wrapped`
  does not wrap framed blocks, so the modules ran off the right edge in a single row and vanished;
  the panel now computes the column count from the available width (`panel_column_count`) and lays
  un-placed modules out row by row, so every module is visible and wraps into a grid. Verified in
  the browser (WASM) build.
- **Engine / Plugin editor (`seclab-plugin`)** — turning a knob **in the plugin editor** during
  playback no longer clicks. The live-update path landed first, but the embedded editor still
  kicked a full engine rebuild on every audible edit — including a plain knob move — and that
  rebuild swapped in a fresh, state-reset engine, clicking anyway. The editor now rebuilds **only
  when the graph structure changes** (a node or wire added/removed); a parameter tweak is applied
  live through the host parameters.
- **Engine (`seclab-runtime` / `seclab-nodes` / `seclab-plugin`)** — turning a knob during playback no longer
  corrupts the sound. A parameter change (knob or automation) used to rebuild the whole engine and
  swap it in, resetting every processor's DSP state (oscillator phase, filter memory, envelope
  stage) — a click on every change, ~60 a second while dragging. Parameters now update the running
  engine **in place** via a new `Processor::set_params` (implemented for every node in the default
  voice), so the sound retunes smoothly; a full rebuild happens only for structural edits or a node
  without live support.
- **Editor (`seclab-editor`)** — exporting or saving a project no longer drops edited parameter
  values. `PatchView::to_doc` built the document from the graph shape alone, so every knob
  edited in the inspector reverted to its registry default on export/import; it now copies the
  inspector values into the document. Guarded by new end-to-end interface tests
  (`seclab-editor/tests/e2e_interface.rs`) that drive `EditorApp` through the public UI API.

## [0.0.1] - 2026-09-14

The first cut release. The first development cycle, building the engine, node library,
editor, plugin export, and the AI assistant from the ground up. Highlights by area:

### Added

- **Graph engine (`seclab-core`)** — a validated node/port/edge graph and an allocation-free,
  topologically-scheduled block processor; signal-typed ports (audio / control) with
  connection rules (type match, single-driver inputs, no cycles).
- **Node library (`seclab-nodes`)** — oscillator (anti-aliased), noise, biquad and
  state-variable filters, ADSR envelope, tempo-syncable LFO, math/routing nodes, delay and
  reverb, waveshaper, MIDI input, polyphony/voice allocation, audio I/O, and macro-nodes
  (nested subgraphs). Control-rate modulation via **VCA** (amplitude), **VCF** (cutoff),
  and **VCO** (pitch). A public registry for third-party nodes and an auto-generated node
  reference.
- **Project format (`seclab-project`)** — RON `ProjectDoc` (format version 1) with structural
  validation, a migration path, parameter mapping/automation, and a modulation matrix.
- **Runtime (`seclab-runtime`)** — real-time engine with lock-free background rebuilds for
  editing a running patch without dropouts.
- **Editor (`seclab-editor`)** — egui node canvas (pan/zoom), node rendering, drag-to-wire,
  parameter inspector, undo/redo with gesture coalescing, macro modules, presets/banks,
  themes, and applying an assistant proposal as one undoable, auditioned command.
- **Standalone & plugin (`seclab-standalone`, `seclab-plugin`)** — a live standalone editor with a
  cpal audio stream, and a CLAP instrument (nih-plug) that compiles a patch into the
  runtime engine and streams it to the host; VST3/AU via clap-wrapper, validated in CI with
  clap-validator.
- **Signing & notarization (`xtask`)** — `cargo xtask sign` / `cargo xtask notarize`
  code-sign the macOS bundles with a Developer ID identity (hardened runtime + secure
  timestamp) and notarize + staple them via `notarytool`, driven by `$DEVELOPER_ID` /
  `$NOTARY_PROFILE`. The order-sensitive tool argument vectors are pure, unit-tested
  functions; the full process is written up in [`docs/signing.md`](docs/signing.md).
- **AI assistant (`seclab-ai`)** — a grounded, offline-testable assistant stack: system prompt
  built from the live node reference and the RON output contract; a provider abstraction
  with a BYOK keystore and a privacy gate (offline switch, consent, a "what will be sent?"
  payload inspector); a token/cost budget guard; propose → validate → repair convergence;
  and generate / edit / explain / suggest / repair / critique skills.
- **Anthropic provider adapter (`seclab-ai`)** — the reference `AiProvider` speaking the
  Anthropic Messages API. The request/response codec is a pure, always-compiled,
  unit-tested pair over an injectable `HttpTransport` seam; the real blocking HTTP
  transport (`ReqwestTransport`, rustls) lives behind the optional `net` feature, so the
  default build (and CI) links no HTTP stack and can send nothing without an explicit
  opt-in and a BYOK key.
- **OpenAI-compatible provider adapter (`seclab-ai`)** — one `AiProvider` for the Chat
  Completions family (OpenAI and the many gateways/local servers that copy its shape),
  with a configurable endpoint. Same offline-tested codec + injectable-transport structure
  as the Anthropic adapter; the system prompt maps to the leading `system` message and the
  reply text to `choices[0].message.content`. Shares the `net`-gated HTTP transport.
- **Offline / local models (`seclab-ai`)** — a `LocalProvider` reaching a local LLM server
  (Ollama, LM Studio, llama.cpp) through the same `AiProvider` trait and OpenAI-compatible
  codec, pointed at a `localhost` endpoint and keyless by default (an optional bearer for a
  secured local gateway). The request never leaves the machine — no BYOK key, no cloud
  round-trip — so it is the privacy-preserving assistant path.
- **Patch library (`seclab-library`, optional)** — behind the opt-in `library` feature, an
  integration with the embedded [drevo](https://github.com/) graph store via its direct
  Rust API (`redb-backend`, no Bolt server), assessed with a CRUD smoke test. Off by
  default, so the standard build never compiles it.
- **WASM proof of concept (`seclab-editor`)** — the editor compiles to
  `wasm32-unknown-unknown` and runs in a browser through eframe's `WebRunner` (WebGL) via a
  cfg-split entry point (`seclab_editor::web::start`), leaving the native winit launcher
  untouched; the platform-agnostic core (`seclab-core` / `seclab-nodes` / `seclab-project`) is portable
  too, so `.vbp` files load on both. A non-blocking CI `wasm build` job compiles them on
  every push. Build/serve steps in [`docs/wasm.md`](docs/wasm.md). (Browser **audio** is the
  `seclab-engine` crate, below.)
- **Browser audio engine (`seclab-engine`)** — the instrument core (`default_patch`,
  `engine_from_doc`) moved out of `seclab-plugin` into a new crate that depends only on the DSP
  stack (`seclab-core` / `seclab-nodes` / `seclab-project` / `seclab-runtime`), so it carries **no** host
  framework and compiles to `wasm32-unknown-unknown`. `HeadlessSynth` drives a compiled patch
  block by block — build from the default patch or a `.vbp` RON string, feed MIDI note
  on/off, render fixed 128-sample quanta — and the wasm32-only `WasmSynth` (`wasm-bindgen`)
  wraps it as the object a WebAudio `AudioWorklet` calls (`new` / `fromRon` / `noteOn` /
  `noteOff` / `render`). `seclab-plugin` re-exports the crate as `engine_builder`, so its API is
  unchanged; the CI `wasm build` job now also compiles `seclab-engine`.
- **Browser audio prototype (`web/audio`, backlog 000083)** — the engine runs in the browser
  through a WebAudio `AudioWorklet`: a demo page loads the `seclab-engine` wasm into the audio
  thread (the worklet module is the wasm-bindgen `no-modules` glue + a `TextEncoder`/
  `TextDecoder` polyfill — `AudioWorkletGlobalScope` has neither — + the processor, assembled
  into one Blob), a QWERTY keyboard sends MIDI note on/off, and each `process()` quantum is
  one `WasmSynth.render()`. A headless `node web/audio/test/smoke.mjs` verifies the whole
  Rust → wasm → JS path (silent at rest, audible on a note, decays on release, 128-sample
  blocks, malformed patch throws) and runs as a NON-blocking CI `browser audio` job. Verified
  end to end in a real browser via the page's self-test (plays A4, reports the measured output
  peak). Build/run/test steps in [`web/audio/README.md`](web/audio/README.md).
- **In-app project serialization (`seclab-editor`)** — `EditorApp::export_project_ron` /
  `import_project_ron` round-trip the whole patch through the `.vbp` RON format using only
  `seclab-project` and in-memory strings (no filesystem), wired to an egui text-buffer panel.
  Because it avoids browser file APIs, graph editing **and** save/load work in the WASM
  build, closing the browser-editing loop; a failed import leaves the canvas untouched.
- **Web/native runtime boundary** — the shared interchange point is the `.vbp` project
  format (`seclab-project`); the engine (`seclab-core`/`seclab-runtime`), nodes, editor, and assistant
  core all build to `wasm32`, while audio device I/O (`cpal`), plugin export (`nih-plug`),
  and the drevo knowledge graph are native-only. The `library` feature does **not** build
  to wasm — `getrandom` (via `uuid`→`drevo`) and `redb`'s mmap store — verified and guarded
  by the CI `wasm build` job (which now also builds `seclab-runtime` and the default
  `seclab-library`). Written up in
  [`docs/architecture-boundary.md`](docs/architecture-boundary.md).
- **Patches carry per-node parameter values (`seclab-project`, `seclab-plugin`)** — a `.vbp`
  document is now structure **and** knob settings, not just a graph. `NodeEntry` grew an
  optional `values` list (registry `params()` order) that round-trips through RON and is
  omitted when empty, so structure-only and pre-existing documents load unchanged. The
  plugin's engine builder honours a node's stored values when nothing overrides them, so a
  preset can pin a specific sound; host automation still overrides per node at rebuild. This
  is the enabler for the factory preset library (Epic 13) and a silent-until-note default.
  Threading values correctly also fixed a latent id bug: the builder now addresses runtime
  nodes through `ProjectDoc::to_graph_with_remap` instead of assuming document and runtime
  ids coincide.
- **Silent-until-note default patch (`seclab-plugin`)** — the shipped patch is now a
  note-gated voice — `oscillator → svf → vca.in` for audio, `midi-in.gate → adsr → vca.cv`
  for control — with the VCA stored biased shut (`bias = 0`, so `out = in · cv`). The
  envelope is the only thing that opens it, so the instrument no longer drones the instant
  it loads in a DAW; it is silent at rest and sounds when a note plays. Loading a preset
  also seeds the host/editor parameter defaults from its stored values (via
  `seclab_project::build_mappings`), so the VCA's `bias = 0` actually takes effect instead of
  reverting to the registry default.
- **Ladder-filter node (`seclab-nodes`, kind `ladder`)** — a Moog-style four-pole
  (24 dB/octave) resonant low-pass, control-swept like the `vcf`
  (`cutoff = clamp(base_hz + amount_hz · cv)`). Built from `tan`-prewarped TPT one-pole
  stages closed with a **zero-delay-feedback** resonance loop (Zavalishin), so the cutoff
  tunes accurately and it stays stable right up to self-oscillation instead of blowing up
  the way a naive delayed-feedback ladder does. Steeper roll-off and singing resonance the
  two-pole `svf`/`biquad` can't give — the shared filter prerequisite for the Epic 13 Moog
  clones (000143). Ships the env-swept `examples/ladder_bass.ron` factory patch (silent at
  rest, sings on a note) and is in the generated [node reference](docs/nodes.md).
- **Pitch-tracking oscillator node (`seclab-nodes`, kind `pitch-osc`)** — the missing link
  between `midi-in` and audible pitch: it reads the played note's absolute frequency
  (`midi-in.pitch_hz`, in Hz) from a control input and retunes its oscillator to it each
  block, falling back to `base_hz` when no note is held. Plain `oscillator` runs at a fixed
  frequency and `vco` takes an *exponential* octave CV — neither tracks absolute Hz — so
  this is what makes a keyboard-tracking (playable) voice possible, the enabler for the
  Epic 13 clones (000144). Ships the playable `examples/mono_lead.ron` (midi → `pitch-osc`
  → `ladder` → env-gated `vca`), whose test asserts a higher note sounds higher through the
  whole engine; regenerated [node reference](docs/nodes.md).
- **FM operator and supersaw oscillator nodes (`seclab-nodes`, kinds `fm-op` / `supersaw`)** —
  two new pitch-tracking generators broadening the sound-source palette. `fm-op` is a sine
  carrier with a phase-modulation (`mod`) input and a harmonic `ratio`/`index`: chaining
  operators (`op → op.mod`) at musical ratios yields FM synthesis's bell, electric-piano and
  metallic timbres; with `index = 0` or nothing patched into `mod` it is a clean sine.
  `supersaw` is a unison stack of up to nine PolyBLEP sawtooths, symmetrically detuned around
  the tracked pitch and amplitude-normalised (`1/√N`), for fat trance/EDM leads. Both track
  `midi-in.pitch_hz` and rest on `base_hz`; unit-tested (pure sine at `ratio × pitch`, FM
  sidebands enrich the spectrum, detuned unison differs from a single saw, pitch tracking,
  bounded output) plus a registry test; regenerated [node reference](docs/nodes.md).
- **AD envelope and envelope-follower nodes (`seclab-nodes`, kinds `ad` / `env-follower`)** —
  two additions filling out the thin envelope/modulation categories. `ad` is a one-shot
  attack→decay envelope: a rising gate edge fires the full contour and it ignores the gate
  release (a new edge re-triggers) — the "trigger and forget" shape percussion and plucks are
  built from, complementing the sustaining `adsr`. `env-follower` rectifies an audio input and
  smooths it with separate attack/release one-pole ballistics into a control signal that rides
  the input's loudness — the source for auto-wah (envelope → cutoff), dynamic tremolo and
  ducking (audio → CV). Unit-tested (AD — rise/fall to zero, release ignored, retrigger, idle;
  follower — tracks amplitude, louder→higher, decays on silence, attack faster than release)
  plus a registry test; regenerated [node reference](docs/nodes.md).
- **Sample & hold and slew-limiter nodes (`seclab-nodes`, kinds `sample-hold` / `slew`)** — two
  modulation utilities. `sample-hold` latches its `in` value on each rising edge of a `trig`
  input and holds it between triggers — fed noise and a clock it gives stepped-random
  modulation, fed an LFO it quantises it into clocked stairs. `slew` bounds a control signal's
  rate of change with **separate rise and fall** limits (a generalised, asymmetric `glide`):
  portamento, rounded steps, lopsided ramps, and taming of abrupt CV jumps; zero times pass
  through unchanged. Unit-tested (S&H — holds until first trigger, latches on the edge,
  re-samples each edge; slew — step is rate-limited, rise/fall independent, zero passes
  through, primes to the first input) plus a registry test; regenerated
  [node reference](docs/nodes.md).
- **Ring modulator and bitcrusher effect nodes (`seclab-nodes`, kinds `ring-mod` / `bitcrusher`)**
  — two effects broadening the effect category. `ring-mod` multiplies the input by an internal
  sine carrier (`freq_hz`) with a dry/wet `mix`, producing the inharmonic sum-and-difference
  sidebands of the classic ring modulator (metallic, bell, robot-voice) — self-contained,
  unlike the bare `mul` node. `bitcrusher` degrades the signal two ways: bit-depth
  quantisation to `2^bits` levels and sample-rate decimation (hold each sample for
  `downsample` steps), with a dry/wet `mix`. Unit-tested (ring-mod — dry passthrough at
  mix 0, bounded full-wet product that reshapes the signal, carrier frequency matters, param
  clamp; bitcrusher — dry passthrough, low bit depth collapses to few levels, downsampling
  holds runs of samples, param clamp) plus a registry test; regenerated
  [node reference](docs/nodes.md).
- **Math utility nodes: subtract, rectify, attenuvert (`seclab-nodes`, kinds `sub` / `rectify` /
  `attenuvert`)** — three small stateless utilities filling out the math category. `sub` is
  `a - b` (the difference counterpart to `add`). `rectify` is `|in|` (full-wave rectifier —
  octave-up fuzz for audio, bipolar→unipolar for control). `attenuvert` is `in·scale + offset`,
  the workhorse CV utility: a negative `scale` inverts (subsuming a plain invert), `offset`
  shifts the centre, together mapping a modulator into the range a destination wants. Added to
  `seclab-nodes/src/math.rs` alongside the existing gain/add/mul/mix/clamp; unit-tested and covered
  by a registry test; regenerated [node reference](docs/nodes.md).
- **Tremolo and chorus effect nodes (`seclab-nodes`, kinds `tremolo` / `chorus`)** — two
  time-varying effects, each self-contained with its own internal LFO. `tremolo` scales the
  amplitude with a sine LFO (`rate_hz`, `depth`), sweeping the gain between unity and
  `1 - depth` — the vintage amp shimmer / pulsing pad. `chorus` mixes in one LFO-modulated
  delay tap (a fractional, linearly-interpolated delay line wobbling around ~12 ms by
  `depth_ms` at `rate_hz`), whose moving-tap Doppler detune thickens and widens the sound,
  balanced dry/wet by `mix`. Unit-tested (tremolo — depth-0 transparency, gain swings between
  1 and 1-depth on a DC input, faster rate → more troughs, depth clamp; chorus — dry
  passthrough, the delayed tap starts silent then sounds, wet reshapes the signal, silent
  stays silent, mix clamp) plus a registry test; regenerated [node reference](docs/nodes.md).
- **Pulse-width and hard-sync oscillator nodes (`seclab-nodes`, kinds `pwm` / `hard-sync`)** — two
  more pitch-tracking generators. `pwm` is a PolyBLEP band-limited pulse with an adjustable
  duty cycle (`width`): 50% is a square, narrower widths thin the waveform toward a bright,
  nasal spike; both discontinuities are PolyBLEP-corrected so it stays alias-free. `hard-sync`
  runs a slave sawtooth at `sync_ratio ×` the master (played) pitch and hard-resets the slave's
  phase every master cycle — the tearing, formant-swept "sync lead"; at ratio 1 it is a plain
  saw. Unit-tested (pwm — 50% is a balanced square, narrow pulse is asymmetric, pitch tracking,
  width clamp; hard-sync — ratio 1 is a plain saw, higher ratio adds crossings, output stays
  periodic at the master pitch, pitch tracking + ratio clamp) plus a registry test; regenerated
  [node reference](docs/nodes.md).
- **Showcase example patches for the new nodes (`examples/`, 000160)** — three factory patches
  demonstrating the recent additions end-to-end in the real engine: `supersaw_lead.ron`
  (supersaw → envelope-swept ladder → note-gated VCA, a fat trance lead), `fm_ep.ron` (a
  two-operator FM electric piano — a `fm-op` modulator into a `fm-op` carrier's `mod` input,
  plucked by a no-sustain envelope), and `auto_wah.ron` (a built-in saw drone through a
  `tremolo` whose amplitude an `env-follower` tracks to sweep a `vcf` cutoff — the classic
  auto-wah). Each is wired into the `seclab-plugin` examples manifest and covered by a targeted
  engine test (supersaw lead / FM EP silent at rest and sounding on a note; auto-wah drones
  audibly and stays bounded).
- **AudioUnit validation gate (`cargo xtask validate-au` + CI, 000161)** — a new xtask
  subcommand reads the built `.component`'s type/subtype/manufacturer codes from its
  `Info.plist` and runs Apple's `auval -v` on them — the authoritative macOS AudioUnit check
  (format negotiation, render at every sample rate, parameter setting, MIDI). A non-blocking CI
  `au validate` job builds the AUv2 via clap-wrapper and runs it, so the wrapped **AU export is
  proven in CI**, not just the CLAP (which the required `clap-validator` gate already covers).
  The `auval_args` argument builder is unit-tested; the job is advisory because the wrapped-AU
  build is heavy and `auval` is macOS-only.
- **Minimoog Model D factory clone (`examples/minimoog.ron`, Epic 13 / 000137)** — the
  first full playable clone: three detuned pitch-tracking oscillators (unison, +6 cents,
  and one an octave down) mixed into an envelope-swept `ladder` and a note-gated VCA. It
  tracks the played pitch, stays silent at rest, and sounds on a note (all asserted in the
  examples test). `pitch-osc` gained a `detune_semitones` parameter (±24, backward
  compatible) to build the oscillator stack that gives the voice its fatness.
- **Glide (portamento) node (`seclab-nodes`, kind `glide`)** — a control-rate slew that ramps
  its input toward each new value over `glide_ms`, so a pitch wired through it slides
  between notes instead of jumping. Wraps the existing `Smoother`; the first value snaps in
  (a patch sounds at pitch on the first note) and `glide_ms = 0` is transparent pass-through.
- **Moog Minitaur factory clone (`examples/minitaur.ron`, Epic 13 / 000136)** — a mono bass
  voice: two detuned saws plus a square sub an octave down (`pitch-osc`), a `glide` stage on
  the pitch, an envelope-swept `ladder`, and a note-gated VCA. Silent at rest, plays on a
  note, tracks pitch, and carries portamento (asserted in the examples test).
- **Behringer Neutron factory clone (`examples/neutron.ron`, Epic 13 / 000139)** — two
  detuned pitch-tracking oscillators through an envelope-swept multimode `vcf`, a
  `waveshaper` overdrive and a note-gated VCA, with an in-voice `fb-delay` mixed back in
  (dry + wet) so the echoes ring on past the gate. Built entirely from existing nodes;
  playable, silent at rest, sounds on a note (asserted in the examples test).
- **Moog Grandmother factory clone (`examples/grandmother.ron`, Epic 13 / 000138)** — a
  saw + triangle pair (`pitch-osc`) through an envelope-swept `ladder` and a note-gated VCA
  into the `reverb` node (Freeverb, generous dry/wet) for the semi-modular's spring-reverb
  ambience. Built from existing nodes; playable, silent at rest, sounds on a note.
- **Multiband distortion effect patch (`examples/maul.ron`, Epic 13 / 000142)** — an
  fxpansion-Maul-style three-band distortion, built from existing nodes: a rich saw split
  into low / mid / high by two `svf` crossovers (the low band is one filter's lowpass; the
  mid and high come from cascading the highpass into a second filter), each band driven by
  its own `waveshaper` (foldback / saturate / hard-clip) and recombined through a trim gain.
  An effect demo with a built-in source, so it sounds without a note; the examples test
  asserts the three-band structure and audible output.
- **Korg Minilogue XD factory clone (`examples/minilogue.ron`, Epic 13 / 000140)** — the
  first **polyphonic** factory patch, proving the voice-allocation system end to end. Four
  independent voice chains, each fed by a `voice-in` node bound to its own slot of the
  `PolyNoteSource` (which the plugin already drives through its `VoiceAllocator` on every
  note), are summed into a `reverb`. Each voice is two detuned saw VCOs plus a triangle
  "digital" oscillator → an envelope-swept `ladder` → a note-gated VCA. Polyphony needed no
  engine change — it is expressed in the graph as parallel voices. The examples test plays a
  three-note chord and asserts it sums to more energy than a single note (and stays silent
  at rest). The digital multi-engine is approximated with the triangle oscillator; a true
  wavetable oscillator is left as a future node.
- **Per-note gate node (`seclab-nodes`, kind `key-gate`)** — emits `1.0` while a specific MIDI
  note is held in any voice, else `0.0` (backed by a new `PolyNoteSource::note_gate(note)`
  query). Because it reads the polyphonic note source, several keys can be held at once, so
  a drum kit can trigger kick + hat together off one note stream.
- **Drum-machine kit factory patch (`examples/drumkit.ron`, Epic 13 / 000141)** — a
  TR-style kit synthesised from existing nodes: a kick (a `vco` sine whose pitch drops via a
  fast envelope), a snare (`noise` + a tone), and a hat (highpassed `noise`), each fired by
  its own `key-gate` on notes 36 / 38 / 42 and summed. Silent at rest, each drum triggers on
  its note, and — because the gates are polyphonic — several drums sound together (all
  asserted in the examples test). **This completes Epic 13** (factory preset library): six
  factory patches ship — Minimoog Model D, Moog Minitaur, Moog Grandmother, Behringer
  Neutron, Korg Minilogue XD (polyphonic), a multiband distortion effect, and this kit.
- **Documentation** — a [node reference](docs/nodes.md), a
  [user guide](docs/first-plugin.md) (build your first plugin), a
  [developer guide](docs/adding-a-node.md) (add your own node), a
  [real-host testing checklist](docs/host-testing.md) (manual DAW QA — kept in sync with the
  produced bundles by an xtask test), a [signing/notarization guide](docs/signing.md), and
  tested starter patches under [`examples/`](examples).

### Fixed

- **AU (AudioUnit) bundle now registers and is branded (`xtask bundle-auv2`)** — clap-wrapper
  generates a correct `AudioComponents` plist but installed it into the `.component` only
  flakily, so some builds produced a bundle with an `APPL` plist and no registration
  (`auval` "didn't find the component"). `bundle-auv2` now installs the generated plist
  deterministically and rebrands the manufacturer, so the AU validates (`auval` succeeds)
  and hosts list it as **`ice1x: SecLab`** instead of clap-wrapper's default
  `cleveraudio.org: seclab-plugin`.

### Changed

- **The full node editor now runs inside the plugin window (`seclab-plugin`)** — the read-only
  run-view (000067) is replaced by the real `seclab_editor::EditorApp`, rendered through
  `nih_plug_egui` into the plugin's own window: the same editor as the standalone, seeded
  with the patch the instance is playing. A structural edit mirrors the new graph into the
  shared project doc and kicks the off-audio-thread engine rebuild, so **the sound follows
  the canvas inside a DAW**. `EditorApp` grew a frame-independent `render(ctx)` (called by
  both eframe and the plugin host) and `load_doc`; `eframe` is now optional behind
  `seclab-editor`'s `app` feature, so the plugin embeds the editor **without** pulling
  winit/eframe. Inherent plugin-format limits: the host-automatable parameter list is fixed
  at load (parameters of nodes added in-session appear to host automation only after a
  reload), and the rebuild is structural (new nodes take registry-default parameter values).
  The `gui` build and its edit→rebuild wiring compile-check in CI; the interactive/audible
  result is verified in a real host.
- **Unified egui on 0.31** — the workspace editor stack (`seclab-editor`, `seclab-standalone`) moved
  from egui/eframe 0.36 to **0.31**, the version the plugin's in-window egui host
  (`nih_plug_egui`) already uses. The tree previously carried two egui versions side by
  side; now there is **one**. This removes the version wall that blocked reusing the real
  `EditorApp` inside the plugin window, so the same editor code can render natively, in the
  browser, and (next) embedded in a DAW — one shared codebase instead of a second,
  drifting implementation. No behavioural change; native/wasm builds, tests, clippy
  (`-D warnings`), and the `gui` build all stay green.

[Unreleased]: https://github.com/ice1x/SecLab/compare/v0.1.0-beta.1...main
[0.1.0-beta.1]: https://github.com/ice1x/SecLab/releases/tag/v0.1.0-beta.1
