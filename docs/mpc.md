# SecLab on the Akai MPC

> **Status: experimental, not yet tried on an MPC.** Every part below is built and checked in
> CI with inMusic's own MPC Plugin SDK tools: its host simulator plays the plugin the way the MPC
> firmware does, and its validator checks the plugin folder. Nobody has loaded a SecLab export
> on real MPC hardware yet; that is backlog task 000277. Save your MPC project before loading
> a SecLab plugin, because a third-party plugin can crash the MPC.

SecLab can export a patch as a plugin for the **standalone Akai MPC**, which runs plugins
without a computer. The export is a plugin folder. Copy it to a USB drive or SD card, put the
card in the MPC, and the patch appears in the MPC's plugin browser under **External Plugins**.
An instrument patch loads as a plugin program you play from the pads or keys. An effect patch
loads as an insert.

## What you need

- An MPC on **MPC OS 3.10.1 or later**. Earlier firmware cannot load third-party plugins. To
  check your version, open **Preferences → Info**.
- External plugins switched on, once: **Preferences → Enhancements (Beta)** → turn on
  **Enable Enhancements** and then **External Plugin Support**.
- The **MPC templates**: `SecLab-<version>-MPC-templates.zip` from the
  [Releases](https://github.com/ice1x/SecLab/releases) page. It holds the plugin library built
  for both kinds of MPC processor. Releases after 0.1.0-beta.1 include it. Unzip it into a
  folder. The Export dialog looks in `~/Library/Application Support/SecLab/MPC templates` by
  default, and you can point it anywhere else.

| MPCs | Kind | What a SecLab plugin can do |
| --- | --- | --- |
| MPC X, X SE, Live, Live II, One, One+, Key 61, Key 37, Force | 32-bit | Instruments and effects, touch-screen pages, Q-Link knobs |
| MPC Live III, MPC XL and later | 64-bit | The same |
| MPC Sample (firmware 1.4.0+) | 64-bit, effects only | An effect's six main controls on its three knobs (and SHIFT) |

## Export a patch

1. Open the patch in SecLab and click **Export plugin**.
2. Choose **Akai MPC** at the top of the dialog.
3. Name the plugin. The dialog shows the four-character id the MPC will know it by. The same
   name always gets the same id, so re-exporting a patch updates the plugin in your MPC
   projects instead of adding a second one.
4. In **Drive or folder**, enter the MPC's USB drive or SD card (for example `/Volumes/MPC`).
   You can also enter any folder and copy the result to the drive later.
5. Check that **MPC templates folder** points at the unzipped templates, then click **Export**.

SecLab writes `VST2 Plugins/ice1x - VST - <Name>/` on that drive, creating `VST2 Plugins` if
needed. Re-exporting the same name replaces the folder. The MPC export only copies files, so it
works on macOS, Windows and Linux. Put the drive in the MPC, open the plugin browser, and look
under **External Plugins**.

**MPC Sample:** the plugin goes onto its microSD card in **SD Card Access** mode, and external
plugins are switched on in **MIDI Config → Dev Enhancements (Beta) → Custom Plug-In Support**.
Export to the card while it is mounted. Eject it on the computer before leaving SD Card Access
mode, or the copy may be incomplete.

## What the plugin looks like on the MPC

The MPC never shows SecLab's own editor. A plugin's UI on the MPC is data files that the export
generates from the patch's **Panel**:

- **Controls.** Every control shown on the Panel is a plugin parameter. To keep a control off
  the MPC, untick *show on panel* in the inspector; that control then keeps the patch's value.
- **Knobs, faders, switches and sliders.** A control looks on the MPC the way it looks on the
  Panel: a knob is a knob, a fader is a fader, and a slider is the MPC's own plain slider. Change
  it with the control type in the inspector. Envelope stages are faders and everything else is a
  knob unless you change them. A control whose range goes equally below and above zero, such as
  a detune, is drawn from the centre. The graphics are the MPC Plugin SDK's red theme.
- **Choices.** Controls that pick one of a list, such as a waveform or a filter type, show the
  name (`Saw`, `LP`), and double-tapping one opens the list. Set one to *switch* on the Panel to
  get buttons instead: an on/off control becomes a toggle, and a list of two to four becomes a
  row of buttons. A longer list, such as an LFO's note division, stays a knob with the list.
- **Parameter names.** Names are shortened to fit the MPC screen: the unit is dropped, and a
  module tag is added only where two names would otherwise read the same (`Cutoff`, `Ads2 Attack`).
- **Touch-screen pages.** Each page is a 4 × 4 grid of controls. Every module keeps its own
  columns, so one bank of four Q-Link knobs never mixes two modules. A page is named after its
  first module.
- **MPC Sample knobs.** An effect gets its first continuous Panel controls on the three knobs.
  The next three go on the SHIFT layer, and switches such as a filter's mode come last.

## Current limits

- **Large patches.** A large patch can need more than the six pages the MPC's function keys
  reach. The Juno-60 patch needs eight. Hide controls from the Panel to fit.
- **CPU.** The 32-bit MPCs are slow, roughly like a phone from 2013. How much each patch costs
  on them is not measured yet (backlog 000275). Start with small patches, and use one instance
  per patch.
- **Effects get no MIDI.** This is the MPC's rule, not SecLab's. An effect patch cannot use
  notes.
- **Sample rate.** The MPC runs at 44.1 kHz with blocks of 32–512 samples. SecLab handles any
  block size, sample-accurately.

## Troubleshooting

- **The plugin is not listed.** Check the firmware version and both switches under
  **Enhancements (Beta)**. Make sure the folder is directly inside a folder named exactly
  `VST2 Plugins` at the top level of the drive.
- **"Failed to load".** Re-export with the templates from the same SecLab release as the app.
  If that does not help, try the MPC's internal drive: some USB drives are mounted in a way
  that does not allow loading programs from them.
- **The plugin changed but the MPC shows the old one.** Remove the plugin from the track and
  add it again after replacing its folder. Restart the MPC if the pages changed.

The MPC plugin is built with inMusic's
[MPC Plugin SDK](https://github.com/inmusic-software/mpc-plugin-builder-sdk) (MIT; see
`NOTICE`). "MPC" and "Akai" are trademarks of inMusic Brands, Inc. SecLab is not affiliated
with or endorsed by inMusic.
