#!/usr/bin/env bash
# Runs the MPC Plugin SDK's host simulator (`host_sim`, inMusic, MIT) against the native build
# of seclab-mpc, the way the MPC loads it: from `VST2 Plugins/<Manufacturer> - VST - <Name>/`
# folders on a drive, once as an instrument and once as an effect, at several block sizes.
# The library finds its folder from its own path, so no environment variable is involved.
#
# Usage: host-sim.sh <path to host_sim> <path to libseclab_mpc.so | .dylib>
# Exit status: non-zero if host_sim reports any failure or the folder identity is not reported.
set -euo pipefail

host_sim=$1
lib=$2
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
ext=${lib##*.}

# make_folder <name> <kind> <uid> <inputs> <patch file>: prints the library path inside it.
make_folder() {
    local dir="$work/VST2 Plugins/SecLab CI - VST - $1"
    mkdir -p "$dir/VST" "$dir/Content"
    cp "$lib" "$dir/VST/plugin.$ext"
    cp "$5" "$dir/Content/patch.vbp"
    cat >"$dir/plugin.json" <<JSON
{"name": "$1", "manufacturer": "SecLab CI", "version": "1.0.0", "format": "vst2",
 "kind": "$2", "uid": "$3", "numInputs": $4, "numOutputs": 2,
 "file32": "VST/plugin.so", "file64": "VST/plugin.so"}
JSON
    echo "$dir/VST/plugin.$ext"
}

# check <name> <isInstrument> <library>
check() {
    echo "::group::$1 — dump"
    local dump
    dump=$("$host_sim" "$3" dump)
    echo "$dump"
    echo "::endgroup::"
    grep -q "\"name\": \"$1\", \"vendor\": \"SecLab CI\"" <<<"$dump" ||
        { echo "error: $1 does not report its plugin.json identity"; exit 1; }
    grep -q "\"isInstrument\": $2" <<<"$dump" ||
        { echo "error: $1 is not reported as isInstrument=$2"; exit 1; }
    for block in 32 128 512; do
        echo "::group::$1 — test, $block-frame blocks"
        "$host_sim" "$3" test --block "$block" --notes 48,55,60,64
        echo "::endgroup::"
    done
}

instrument=$(make_folder "Juno CI" instrument "SCi1" 0 "$here/../../examples/juno60.ron")
effect=$(make_folder "Crusher CI" effect "SCe1" 2 "$here/tests/fixtures/crusher-fx.vbp")
check "Juno CI" true "$instrument"
check "Crusher CI" false "$effect"
echo "host_sim: instrument and effect passed with no failures"
