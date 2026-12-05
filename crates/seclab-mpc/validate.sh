#!/usr/bin/env bash
# Exports an instrument and an effect with "Export for MPC" (the `export_mpc` example: what the
# editor's Export dialog runs) from the cross-built template libraries, then checks each plugin
# folder with the MPC Plugin SDK's `validate.py` (inMusic, MIT): ELF class/machine, ET_DYN,
# only allowed DT_NEEDED libraries, GLIBC symbol versions ≤ the MPC's, `VSTPluginMain`
# exported, folder / plugin.json / params.json agreeing, the generated `Plugin Skins/`,
# `version.xml`, and the effect's MPC Sample Knob FX mapping. Each params.json is what the
# native build reports to the SDK's `host_sim` from a copy of the exported folder (the ARM
# binaries cannot run here).
#
# Usage: validate.sh <SDK dir> <host_sim> <native lib (.so/.dylib)> <templates dir>
#   <templates dir> holds seclab-mpc-arm32.so and seclab-mpc-arm64.so (cross-build.sh output).
set -euo pipefail

sdk=$1
host_sim=$2
native=$3
templates=$4
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# check <name> <patch file>
check() {
    local line folder probe
    line=$(cargo run -q --release -p seclab-export --example export_mpc -- \
        "$2" "$1" "$templates" "$work/drive")
    echo "exported $line"
    folder="$work/drive/VST2 Plugins/ice1x - VST - $1"
    # What the binary reports, from the native build in a copy of the exported folder.
    probe="$work/probe/ice1x - VST - $1"
    mkdir -p "$work/probe"
    cp -R "$folder" "$probe"
    cp "$native" "$probe/VST/native.${native##*.}"
    "$host_sim" "$probe/VST/native.${native##*.}" dump >"$work/$1.params.json"
    python3 "$sdk/tools/validate.py" "$folder" --params "$work/$1.params.json"
}

check "Juno CI" "$here/../../examples/juno60.ron"
check "Crusher CI" "$here/tests/fixtures/crusher-fx.vbp"
