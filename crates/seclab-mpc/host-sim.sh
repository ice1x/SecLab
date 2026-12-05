#!/usr/bin/env bash
# Runs the MPC Plugin SDK's host simulator (`host_sim`, inMusic, MIT) against the native build
# of seclab-mpc, the way the MPC loads it: from `VST2 Plugins/<Manufacturer> - VST - <Name>/`
# folders on a drive, once as an instrument and once as an effect, at several block sizes.
# The library finds its folder from its own path, so no environment variable is involved.
#
# It also checks that host_sim's parameter dump (names, kinds, choices) of the Juno CI
# instrument and of the switch-test patch still equals the skin generator's golden inputs
# (tests/fixtures/skins/params.json, …/switches/params.json); UPDATE_FIXTURES=1 rewrites them.
#
# Usage: host-sim.sh <path to host_sim> <path to libseclab_mpc.so | .dylib>
# Exit status: non-zero if host_sim reports any failure, the folder identity is not reported, or
# a dump drifted from its fixture.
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

# same_as_fixture <name> <dump> <fixture>: the dump equals the committed golden input.
same_as_fixture() {
    if [ -n "${UPDATE_FIXTURES:-}" ]; then
        printf '%s\n' "$2" >"$3"
    elif ! diff <(printf '%s\n' "$2") "$3"; then
        echo "error: the $1 dump differs from $3 (regenerate with UPDATE_FIXTURES=1)"
        exit 1
    fi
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
switches=$(make_folder "Switches CI" instrument "SCs1" 0 "$here/tests/fixtures/switches.vbp")
check "Juno CI" true "$instrument"
check "Crusher CI" false "$effect"
fixtures="$here/tests/fixtures/skins"
same_as_fixture "Juno CI" "$("$host_sim" "$instrument" dump)" "$fixtures/params.json"
same_as_fixture "Switches CI" "$("$host_sim" "$switches" dump)" "$fixtures/switches/params.json"
echo "host_sim: instrument and effect passed with no failures"
