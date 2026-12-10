# Licenses, file by file

SIMI-MG v0.1.0, 1OF1 Research / Agent Embassy, 2026. Two licenses, no third
one hidden anywhere. Data a study produces with the instrument belongs to
that study under its own consent and governance; neither license reaches it.

## CC BY 4.0 (`LICENSE-SPEC.txt`)

- `SIMI-MG-SPEC.md`, `README.md`, `LICENSES.md`, `MANIFEST.md`,
  `TEST-LOG.md`
- `CITATION.cff`, `CITATION.bib`, `SHA256SUMS`
- `schema/output.schema.json`
- `fixtures/` — every synthetic cohort and observation file
- `golden/` — every golden output

Reuse, including commercial reuse, with credit travelling with the work,
a link to the license, and changes indicated.

## Apache-2.0 (`LICENSE-CODE.txt`, verbatim license text)

- `src/main.rs`, `tests/cli.rs`
- `Cargo.toml`, `Cargo.lock`

Permissive, with the explicit patent grant and notice terms of Apache-2.0.
The code is dependency-free Rust, standard library only, so no third-party
code license travels with it.

## Outside this directory

The companion manuscript is a separate artifact in the release package and
states its own license in its own text; nothing here relicenses it. The
license texts themselves (`LICENSE-CODE.txt`, `LICENSE-SPEC.txt`) are
reproduced for notice. No trademark is claimed. A modified instrument is
"derived from SIMI-MG v0.1.0", never SIMI-MG v0.1.0 itself.
