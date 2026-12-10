# SIMI-MG v0.1.0 — instrument release manifest

2026-12-10. 1OF1 Research / Agent Embassy. SIMI-MG is a named
multidimensional measurement profile with no composite; proposed, not
validated. Exact bytes are pinned in `SHA256SUMS` (SHA-256, every release
file except `SHA256SUMS` itself; verify with `sha256sum -c SHA256SUMS`
from this directory). The v0.1.0 tag pins this release.

## Versions

- Instrument and specification: SIMI-MG v0.1.0 (`SIMI-MG-SPEC.md`)
- Reference scorer: `simi-mg` 0.1.0 (`Cargo.toml`, edition 2021,
  dependency-free Rust, standard library only)
- Output schema: `schema/output.schema.json`, JSON Schema draft 2020-12,
  identifier `simi-mg-v0.1.0-output`
- Canonical input hashing: `simi-mg-canonical-csv-v1`, SHA-256 (spec §5)
- Tested with: rustc 1.100.0 (0ef1bc386 2026-11-09), cargo 1.100.0
  (3acc79c0c 2026-11-05)

## Artifacts and licenses

| Artifact | License |
|---|---|
| `SIMI-MG-SPEC.md`, `README.md`, `LICENSES.md`, `MANIFEST.md`, `TEST-LOG.md` | CC BY 4.0 |
| `CITATION.cff`, `CITATION.bib`, `SHA256SUMS` | CC BY 4.0 |
| `schema/output.schema.json` | CC BY 4.0 |
| `fixtures/` — 20 synthetic fixtures, cohort and observations each | CC BY 4.0 |
| `golden/` — 15 exact golden outputs | CC BY 4.0 |
| `src/main.rs`, `tests/cli.rs`, `Cargo.toml`, `Cargo.lock` | Apache-2.0 |
| `LICENSE-CODE.txt`, `LICENSE-SPEC.txt` | license texts, reproduced for notice |

File-level detail: `LICENSES.md`. The companion manuscript is a separate
artifact in the release package and states its own license. No DOI is
claimed in any file here.

## Test command and result

```sh
cargo test --offline
```

Exit 0, in place and in a clean environment (fresh copy, fresh empty cargo
home, offline): 1 unit test and 18 command-line tests pass. Full output,
independent brute-force checks, schema validation, and fixture results:
`TEST-LOG.md`. Build output (`target/`) is not part of the release.
