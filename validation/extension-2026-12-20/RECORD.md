# Validation extension — 2026-12-20

Lands in the validation home only. The sent v0.1.0 release is
untouched; nothing here changes a released byte, a released fixture,
or a released golden output. Synthetic cases only.

## What was run on the standing material first

- Scorer test suite (release instrument): 18 passed, 0 failed
  (cargo test, 2026-12-20), including the 15 golden outputs matched
  byte for byte and the malformed-input refusals.
- Reliability guard (this validation home): 9/9 tests pass
  (test_reliability.py, 2026-12-20); the synthetic demonstration
  output reproduces (24 cells; values as recorded 2026-12-10).

## What was added

Six scoring fixtures with hand-derived expected outputs, derived
from the specification before the scorer was run on them:

- solo-adhered — one rule, one adhered cell: confirmed, bounds 1/1–1/1.
- solo-lapsed — one lapsed cell: broken, strict 0/1.
- partial-breaks — adhered then partial: broken, strict 1/2
  (a partial cell breaks persistence but still counts as observed).
- exception-plus-adhered — adhered plus a justified exception:
  confirmed, strict 1/1 (the exception cell is neutral: it neither
  breaks nor enters the strict denominator).
- attrition-after-lapse — lapsed then attrited: broken (attrition
  after a lapse does not rescue the rule into indeterminate).
- flagged-adhered — adhered with critical_flag 1: confirmed, and
  the separate gate reports critical_flag_present with 1 flagged
  cell; the flag does not change the class or the strict fraction.

Three refusal fixtures, each refused by name with exit 2 and no
score printed: bad-outcome-token ("unknown outcome adhered-ish"),
inverted-window ("invalid window"), bad-flag-value
("critical_flag must be 0 or 1").

One worked example: run-example.sh scores solo-adhered and compares
the output byte for byte with the stored expected result, printing
a plain reading of the result. A stranger can replay it end to end.

## Proof, three rounds

- Round 1 (build/run): every scoring fixture's scorer output matched
  its hand derivation on class, strict fraction, bounds, and gate.
- Round 2 (independent recount): check_extension.py recomputes each
  fixture from its CSVs with separately written logic and compares
  hand, recount, and scorer: ALL MATCH, 9/9 cases including refusals.
- Round 3 (replay): all six scoring fixtures re-run and compared to
  the stored expected JSON: byte-identical, 6/6. The worked example
  then passed end to end (exit 0).

## Addendum, later the same day — the worked example widened

`run-example-full.sh` (2,175 bytes, sha256 393a9792…) now stands
beside `run-example.sh`: it scores all six scoring fixtures with the
v0.1.0 scorer, compares each output byte for byte with its stored
expected result, and prints a plain reading of each case as it goes.
Run firsthand 2026-12-20: all six PASS, exit 0; a second run's output
is byte-identical to the first. Its hash is appended to the
validation SHA256SUMS, which re-verifies whole (43/43 OK). The
one-case example stays as the smallest door in; the widened example
is the same door with the whole extension behind it. The sent
v0.1.0 release remains untouched.

## Sensitivity, saved with the outcome

The recount's logic is deliberately simple because these fixtures
are single-rule by design; it proves the six shapes it covers and
nothing about multi-rule interaction, which the release suite's own
fixtures (counterexample, hostile-mixed, disjoint-lapses) already
carry. The extension's flagged-adhered case proves the flag gate
fires beside a confirmed class; it does not test a flagged cell on
an indeterminate rule. New fixtures earn their place beside, never
inside, the frozen release set.
