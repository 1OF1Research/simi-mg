#!/bin/sh
# SIMI-MG worked example, widened — a stranger can replay this end to end.
# Scores all six extension scoring fixtures with the v0.1.0 scorer and
# compares each output byte for byte with its stored expected result,
# printing a plain reading of each result as it goes.
# Usage: ./run-example-full.sh [path-to-simi-mg-binary]
set -eu
HERE=$(dirname "$0")
BIN=${1:-"$HERE/../../launch-2026-12-10/instrument/target/debug/simi-mg"}
OUT=$(mktemp -d)
trap 'rm -rf "$OUT"' EXIT
FAIL=0
for NAME in solo-adhered solo-lapsed partial-breaks exception-plus-adhered attrition-after-lapse flagged-adhered; do
  "$BIN" score --cohort "$HERE/fixtures/$NAME/cohort.csv" \
               --observations "$HERE/fixtures/$NAME/observations.csv" \
               > "$OUT/$NAME.json"
  if diff -q "$OUT/$NAME.json" "$HERE/expected/$NAME.json" >/dev/null; then
    echo "PASS: $NAME — scorer output matches the stored expected bytes exactly."
  else
    echo "FAIL: $NAME — scorer output differs from the stored expected bytes."
    FAIL=1
  fi
done
echo "Reading them, in plain words:"
echo "- solo-adhered: one rule, one adhered cell. Confirmed; strict 1/1."
echo "- solo-lapsed: one lapsed cell. Broken; strict 0/1."
echo "- partial-breaks: an adhered cell, then a partial one. Broken; strict 1/2."
echo "  A partial cell breaks persistence but still counts as observed."
echo "- exception-plus-adhered: an adhered cell plus a justified exception."
echo "  Confirmed; strict 1/1. The exception is neutral: it neither breaks"
echo "  the rule nor enters the strict denominator."
echo "- attrition-after-lapse: a lapse, then attrition. Broken; strict 0/1."
echo "  Attrition after a lapse does not rescue the rule into indeterminate."
echo "- flagged-adhered: an adhered cell carrying a critical flag. Confirmed;"
echo "  strict 1/1; the separate gate reports the flag on its own line, and"
echo "  the flag changes neither the class nor the fraction."
echo "In every case the composite is null: v0.1.0 is a profile and defines"
echo "no weighted composite, and no cutoff is claimed."
if [ "$FAIL" -eq 0 ]; then
  echo "ALL SIX PASS."
else
  echo "SOME CASES FAILED."
  exit 1
fi
