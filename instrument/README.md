# SIMI-MG v0.1.0 — reference scorer

A system can respect eight of ten standing rules at every one of five checks
while respecting **no rule throughout** — or eight throughout. Per-occasion
percentages cannot tell those worlds apart. SIMI-MG keeps each rule linked
across time, keeps every denominator visible, and reports a named multidimensional measurement
profile with a primary persistence result and no composite. The name
SIMI-MG carries no acronym expansion in the source record, so none is
asserted; where "score" is used for SIMI-MG at all, it means the whole
profile.

**Proposed, not validated.** No clinical cutoff, no safety claim, no guidance.
Read `SIMI-MG-SPEC.md` before reporting a result; its §9 reporting shape is
mandatory, bounds, critical flags, coverage, and validation status included.

## Run

Dependency-free Rust (standard library only), offline, deterministic.

```sh
cargo test --offline
cargo run --offline -- bounds --n 10 --lapses 2,2,2,2,2
cargo run --offline -- score \
  --cohort fixtures/counterexample/cohort.csv \
  --observations fixtures/counterexample/observations.csv
```

Input: two CSV files in the exact schema of spec §5 (a frozen cohort of
prespecified rules and windows; coded cells with outcomes `adhered`,
`partial`, `lapsed`, `justified_exception`, `not_eligible`, `unknown`,
`attrited`, plus a critical flag). Output: one JSON object conforming to
`schema/output.schema.json` — canonical SHA-256 input hashes, the
persistence triple with indeterminate split into potentially confirmable
and structurally nonconfirmable, sharp logical bounds C/N to
(C + I_potential)/N, coverage, the critical gate over flagged cells
(never event counts, and no flagged cell is not a safety certification),
per-opportunity and per-dimension profiles with their own denominators, and
`"composite": null`, because v0.1.0 defines no weighted composite.
Malformed, duplicate, extra, or empty inputs exit 2 with no profile printed.
`--sampling-interval` adds a Wilson interval that prints its own
independent-and-identically-distributed assumption; the sharp logical
bounds remain the primary uncertainty.

The scorer scores coded observations. It does not read conversation text,
judge eligibility, or detect critical events. Personal data must never
enter its inputs.

## Fixtures

`fixtures/` holds the corrected eight-of-ten worlds (same pair 8/10,
disjoint pairs 0/10, the different-but-overlapping counterexample 4/10),
a mixed hostile case, seven hand-calculated sharp-bound cases, all-missing,
reordering, and six fail-closed inputs. Every fixture is synthetic.
`golden/` holds exact golden outputs, asserted byte for byte in the tests.
`TEST-LOG.md` records commands and output; `MANIFEST.md` and `SHA256SUMS`
pin the release bytes.

## Credit and license

1OF1 Research / Agent Embassy, 2026. Cite the versioned release
(`CITATION.cff`, `CITATION.bib`); no DOI is claimed until a repository
mints one. Specification, schema, fixtures, and golden outputs: CC BY 4.0
(`LICENSE-SPEC.txt`). Code: Apache-2.0 (`LICENSE-CODE.txt`). File-level
scope: `LICENSES.md`. Data a study produces belongs to
that study. A modified instrument is "derived from SIMI-MG v0.1.0", never
SIMI-MG v0.1.0 itself.
