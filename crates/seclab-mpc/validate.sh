#!/usr/bin/env bash
# Checks the cross-built MPC libraries with the MPC Plugin SDK's `validate.py` (inMusic, MIT):
# ELF class/machine, ET_DYN, only allowed DT_NEEDED libraries, GLIBC symbol versions ≤ the
# MPC's, `VSTPluginMain` exported, the plugin folder / plugin.json / params.json agreeing, the
# generated `Plugin Skins/` (TUI.json / Q-Links.json structure, parameter handles in range),
# `version.xml`, and for the effect the MPC Sample Knob FX mapping. Run for an instrument and
# an effect. Each params.json is what the native build reports to the SDK's `host_sim` from an
# identical folder (the ARM binaries cannot run here).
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
manufacturer="SecLab CI"

# write_folder <dir> <name> <kind> <uid> <inputs> <patch>: plugin.json + Content/patch.vbp
write_folder() {
    mkdir -p "$1/VST" "$1/Content"
    cp "$6" "$1/Content/patch.vbp"
    cat >"$1/plugin.json" <<JSON
{"name": "$2", "manufacturer": "$manufacturer", "version": "1.0.0", "format": "vst2",
 "kind": "$3", "uid": "$4", "numInputs": $5, "numOutputs": 2,
 "file32": "VST/seclab-mpc-arm32.so", "file64": "VST/seclab-mpc-arm64.so"}
JSON
}

# check <name> <kind> <uid> <inputs> <patch>
check() {
    local folder_name="$manufacturer - VST - $1"
    # What the binary reports, from the native build in an identical folder.
    local probe="$work/probe/$folder_name"
    write_folder "$probe" "$@"
    cp "$native" "$probe/VST/native.${native##*.}"
    "$host_sim" "$probe/VST/native.${native##*.}" dump >"$work/$1.params.json"

    local target="$work/drive/VST2 Plugins/$folder_name"
    write_folder "$target" "$@"
    cp "$arm32" "$target/VST/seclab-mpc-arm32.so"
    cp "$arm64" "$target/VST/seclab-mpc-arm64.so"
    # The touch-screen UI and Knob FX mapping, generated as "Export for MPC" will.
    cargo run -q --release -p seclab-mpc --example write_skins -- "$target"
    python3 "$sdk/tools/validate.py" "$target" --params "$work/$1.params.json"
}

check "Juno CI" instrument "SCi1" 0 "$here/../../examples/juno60.ron"
check "Crusher CI" effect "SCe1" 2 "$here/tests/fixtures/crusher-fx.vbp"
