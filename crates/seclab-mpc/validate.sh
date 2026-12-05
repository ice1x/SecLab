#!/usr/bin/env bash
# Checks the cross-built MPC libraries with the MPC Plugin SDK's `validate.py` (inMusic, MIT):
# ELF class/machine, ET_DYN, only allowed DT_NEEDED libraries, GLIBC symbol versions ≤ the
# MPC's, `VSTPluginMain` exported, the plugin folder / plugin.json / params.json agreeing, and
# the generated `Plugin Skins/` (TUI.json / Q-Links.json structure, parameter handles in range)
# plus `version.xml`.
# The params.json is what the native build reports to the SDK's `host_sim` from an identical
# folder (the ARM binaries cannot run here).
#
# Usage: validate.sh <SDK dir> <host_sim> <native lib (.so/.dylib)> <arm32.so> <arm64.so>
set -euo pipefail

sdk=$1
host_sim=$2
native=$3
arm32=$4
arm64=$5
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

name="Juno CI"
manufacturer="SecLab CI"
folder_name="$manufacturer - VST - $name"

# write_folder <dir>: plugin.json + Content/patch.vbp
write_folder() {
    mkdir -p "$1/VST" "$1/Content"
    cp "$here/../../examples/juno60.ron" "$1/Content/patch.vbp"
    cat >"$1/plugin.json" <<JSON
{"name": "$name", "manufacturer": "$manufacturer", "version": "1.0.0", "format": "vst2",
 "kind": "instrument", "uid": "SCi1", "numInputs": 0, "numOutputs": 2,
 "file32": "VST/seclab-mpc-arm32.so", "file64": "VST/seclab-mpc-arm64.so"}
JSON
}

# What the binary reports, from the native build in an identical folder.
probe="$work/probe/$folder_name"
write_folder "$probe"
cp "$native" "$probe/VST/native.${native##*.}"
"$host_sim" "$probe/VST/native.${native##*.}" dump >"$work/params.json"

target="$work/drive/VST2 Plugins/$folder_name"
write_folder "$target"
cp "$arm32" "$target/VST/seclab-mpc-arm32.so"
cp "$arm64" "$target/VST/seclab-mpc-arm64.so"
# The touch-screen UI, generated from the patch's Panel as "Export for MPC" will.
cargo run -q --release -p seclab-mpc --example write_skins -- "$target"
python3 "$sdk/tools/validate.py" "$target" --params "$work/params.json"
