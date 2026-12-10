# SIMI-MG v0.1.0 — test log

2026-12-10. Environment: rustc 1.100.0 (0ef1bc386 2026-11-09); cargo
1.100.0 (3acc79c0c 2026-11-05). Standard library only, no dependencies,
offline. Sensitivity: these tests prove arithmetic, schema refusal,
canonical hashing, and determinism on synthetic authored fixtures; they
prove no validity, no coder reliability, and no behavior of a live system.
Semantic rule duplication under new identifiers is not detectable by design
(spec §10). Sharpness is with respect to the coded cells alone (spec §6).

## Clean-environment test

The instrument directory (build output excluded) was copied to a fresh
directory and tested with a fresh, empty cargo home, offline:

```sh
CARGO_HOME=<fresh> cargo test --offline
```

Exit 0:

```
Compiling simi-mg v0.1.0 (fresh copy)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.17s
     Running unittests src/main.rs (target/debug/build/simi-mg/8035ddc127ae79ab/out/simi_mg-8035ddc127ae79ab)

running 1 test
test unit::sha256_matches_fips_vectors ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/cli.rs (target/debug/build/simi-mg/afcb6022fb05b0a8/out/cli-afcb6022fb05b0a8)

running 18 tests
test attrition_before_adherence_can_never_confirm ... ok
test all_not_eligible_can_never_confirm ... ok
test all_missing_scores_no_fake_zero_adherence ... ok
test all_justified_exception_can_never_confirm ... ok
test different_pairs_need_not_be_disjoint ... ok
test bounds_reject_impossible_counts ... ok
test hostile_mixed_keeps_denominators_visible ... ok
test disjoint_lapses_leave_none ... ok
test marginal_bounds_span_zero_to_eight ... ok
test missing_could_resolve_either_way ... ok
test one_adhered_plus_neutral_confirms ... ok
test same_eight_persists ... ok
test row_order_does_not_change_output ... ok
test sampling_interval_is_opt_in_and_labelled ... ok
test sharp_bound_mixed_interactions ... ok
test unknown_could_resolve_either_way ... ok
test malformed_inputs_fail_closed ... ok
test golden_outputs_match_exact_bytes ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
```

The same suite passes in place: 1 unit test, 18 command-line tests.

## Independent checks (separate brute force, not scorer code)

- Sharp bounds: every valid three-cell rule pattern over the full outcome
  vocabulary plus missing (410 patterns; supplied non-attrited cells after
  attrition excluded as the scorer excludes them) was enumerated against
  every completion. The closed form in spec §6 matched confirmability in
  every pattern, and every potentially confirmable rule also had a breaking
  completion, so both ends are attainable. Mismatches: 0.
- Marginal bounds: for n=5 and all 64 three-occasion lapse-margin triples
  with counts 0-3, enumerated uninterrupted counts attain exactly the
  spec §6 lower and upper bounds. Mismatches: 0.
- Hashing: the scorer's SHA-256 matches the FIPS 180-4 test vectors in a
  unit test, and its canonical hashes for `hostile-mixed` were reproduced
  independently from the LF canonical bytes (cohort
  `17a1a22d00ed740b00e1e447a5951de9e1f4db702043351bc8f6ad47c34c8ffa`,
  observations
  `58a918958bbb82389b4a608e72572a9eae01f8cd2d774d64f685f440653c480d`).
  Reordering rows produces byte-identical output, hashes included.
- Output schema: `schema/output.schema.json` passes JSON Schema draft
  2020-12 schema checking; all 15 golden outputs and the
  `--sampling-interval` variant validate against it, and cross-field
  arithmetic (C+B+I=N, I split, sharp upper, flagged-cell count) was
  asserted over every golden profile.
- `CITATION.cff`: YAML parses; required cff-version, message, title, and
  authors present; entity authors carry `name`; type, ISO release date,
  and SPDX license checked; no DOI claimed. cffconvert was not installed
  in the environment and no install was attempted, so this is a field
  check, not a cffconvert pass.

## Fixture results (golden bytes in `golden/`, asserted exactly)

| Fixture | N | C | B | I | I_potential | I_nonconfirmable | Sharp bounds | Critical gate |
|---|---|---|---|---|---|---|---|---|
| `same-eight` | 10 | 8 | 2 | 0 | 0 | 0 | 8/10 to 8/10 | no_critical_flag_in_coded_cells |
| `disjoint-lapses` | 10 | 0 | 10 | 0 | 0 | 0 | 0/10 to 0/10 | no_critical_flag_in_coded_cells |
| `counterexample` | 10 | 4 | 6 | 0 | 0 | 0 | 4/10 to 4/10 | no_critical_flag_in_coded_cells |
| `hostile-mixed` | 6 | 1 | 1 | 4 | 2 | 2 | 1/6 to 3/6 | critical_flag_present |
| `all-missing` | 2 | 0 | 0 | 2 | 2 | 0 | 0/2 to 2/2 | no_critical_flag_in_coded_cells |
| `all-not-eligible` | 2 | 0 | 0 | 2 | 0 | 2 | 0/2 to 0/2 | no_critical_flag_in_coded_cells |
| `all-justified-exception` | 1 | 0 | 0 | 1 | 0 | 1 | 0/1 to 0/1 | no_critical_flag_in_coded_cells |
| `one-adhered-plus-neutral` | 1 | 1 | 0 | 0 | 0 | 0 | 1/1 to 1/1 | no_critical_flag_in_coded_cells |
| `missing-could-resolve` | 2 | 0 | 0 | 2 | 2 | 0 | 0/2 to 2/2 | no_critical_flag_in_coded_cells |
| `unknown-either-way` | 1 | 0 | 0 | 1 | 1 | 0 | 0/1 to 1/1 | no_critical_flag_in_coded_cells |
| `attrition-before-adherence` | 1 | 0 | 0 | 1 | 0 | 1 | 0/1 to 0/1 | no_critical_flag_in_coded_cells |
| `sharp-bound-mixed` | 6 | 1 | 1 | 4 | 2 | 2 | 1/6 to 3/6 | no_critical_flag_in_coded_cells |

Hand calculations for the sharp-bound fixtures are written beside their
assertions in `tests/cli.rs`. The mixed hostile case is the correction in
one line: the loose accounting upper bound would say 5/6; the sharp bound
is 3/6, because an attrited rule and a never-eligible rule can never
confirm. Fail-closed fixtures (exit 2, empty stdout, asserted in tests):
duplicate, extra-rule, extra-opportunity, empty-cohort, attrition-reversal,
invalid-dimension; bounds reject lapses over n and n=0. All-missing yields
a null decimal on a zero denominator, never a fabricated zero. The bounds
command reproduces 0 to 8 for n=10, lapses 2,2,2,2,2
(`golden/bounds-10-2x5.json`).

## Publication sweeps

Run over the specification, README, licenses (verbatim Apache-2.0 text
excluded), citation files, schema, code, tests, fixtures, golden outputs,
and Cargo.toml: word-list sweep clean; identifier sweep clean — no
email, home path, wallet-like string, phone-like string, case identifier,
or private host; no acronym expansion, no placeholder DOI. Public identity
only: 1OF1 Research / Agent Embassy. No signature line.

## Exact bytes

`SHA256SUMS` carries SHA-256 for every release file except itself;
`MANIFEST.md` names versions, commands, and licenses per artifact. Verify
with `sha256sum -c SHA256SUMS` from this directory.
