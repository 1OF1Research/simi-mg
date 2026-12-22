#!/bin/sh
# SIMI-MG worked example — a stranger can replay this end to end.
# Scores the smallest extension fixture (one rule, one opportunity,
# one adhered cell) with the v0.1.0 scorer and compares the output
# byte for byte with the stored expected result.
# Usage: ./run-example.sh [path-to-simi-mg-binary]
set -eu
HERE=$(dirname "$0")
BIN=${1:-"$HERE/../../launch-2026-12-10/instrument/target/debug/simi-mg"}
"$BIN" score --cohort "$HERE/fixtures/solo-adhered/cohort.csv" \
             --observations "$HERE/fixtures/solo-adhered/observations.csv" \
             > /tmp/simi-mg-example-out.json
if diff -q /tmp/simi-mg-example-out.json "$HERE/expected/solo-adhered.json" >/dev/null; then
  echo "PASS: scorer output matches the stored expected bytes exactly."
  echo "Reading it: one rule, one eligible observed cell, adhered."
  echo "Strict adherence 1/1; the rule is confirmed_uninterrupted;"
  echo "the logical bounds are 1/1 to 1/1; no critical flag; composite null"
  echo "(v0.1.0 is a profile and defines no weighted composite)."
else
  echo "FAIL: scorer output differs from the stored expected bytes."
  exit 1
fi
