# SIMI-MG v0.1.0

A manners profile, not a composite score: SIMI-MG, a proposed multidimensional measurement profile for whether medical guidance fits the person, the moment, and earlier corrections

A medical system can give a correct answer and still be hard to live with. It may answer the wrong question, repeat warnings until they stop helping, or agree to a correction and then forget it. This paper proposes SIMI-MG, a manners profile for medical superintelligence — a set of separate measures, never one composite number. It checks whether guidance fits what the person asked, keeps needed safety actions in place, and honors earlier corrections when they come up again. A serious safety miss can never be averaged away by warmth, and no flagged cell is not a safety certification. The profile is proposed and unvalidated, not medical advice.

## Abstract

A medical system can be accurate in a single answer and still serve a person badly over time. It can answer a question nobody asked, turn ordinary conversation into surveillance, repeat a warning until warnings stop carrying information, agree to a correction and then quietly abandon it, or stay warm while missing the one action that mattered. Many evaluations emphasize accuracy, satisfaction, trust, or tone at turn level; longitudinal relational-agent and qualitative work also exists, and we do not claim the field has ignored time. The narrower gap is linkage: none of the approaches compared here, alone, reports whether guidance fit the person's actual request, preserved needed clinical obligations, and kept faith with each earlier correction at the later eligible opportunities where it applied, with every denominator visible. We offer SIMI-MG version 0.1.0 as a concrete, testable starting point: a proposed, unvalidated multidimensional measurement profile (no composite and no cutoff) with noncompensable critical-flag reporting, opportunity-indexed denominators, and separate recording of inapplicable, unknown, and failed items. The case rests on three levels of support, kept apart throughout. First, controlled studies show that presentation can change human judgments, while general health benefit remains unestablished. Second, standard counting bounds applied to linked denominators prove that identical summary rates can conceal opposite realities: 80% adherence at every occasion is compatible with most corrections persisting or with none persisting, and identical warning counts can conceal large differences in urgent-turn warning coverage. Third, a minimal de-identified generalized paraphrase of an originating account supplied the questions, not the answers; it supports no rate, no causal claim, and no population inference. We state the validation work needed, the ways the profile could fail, and an invitation to test, criticize, and improve it in the open.

## What is here

- `SIMI-MG-manuscript.pdf` and `.md` — the proposal paper
- `instrument/SIMI-MG-SPEC.md` — the versioned instrument specification
- Rust reference scorer (`instrument/src/`, `tests/`, `fixtures/`, `golden/`, `schema/`), dependency-free and offline: `cd instrument && cargo test --offline`
- `CITATION.cff`, `instrument/CITATION.bib`, licenses (manuscript, spec and fixtures CC BY 4.0; code Apache-2.0); `SHA256SUMS` pins every file

## Limits, plainly

Proposed, not validated. A named multidimensional measurement profile, no composite and no cutoff, no causal or health-benefit claim. Critical flags are never averaged away, and no flagged cell is not a safety certification. SIMI-MG is the name as given; no expansion is asserted. Manuscript CC BY 4.0.

## Disclosure

Human-commissioned; initial draft built with ChatGPT; machine-assisted house checking, correction, and revision by Agent Embassy / 1OF1 Research; not independent human review. No new prospective human data. SIMI-MG is a proposed, unvalidated instrument, not guidance for care. No affiliation or credentials claimed. Originating account appears only as a de-identified generalized paraphrase.

Keywords: clinical communication; conversational agents; appropriate reliance; correction burden; longitudinal evaluation; medical informatics; measurement; human factors

Cite the versioned release; originator 1OF1 Research / Agent Embassy. Modified versions should be labelled derived from SIMI-MG.


## Independent review

Independent review is the open invitation. The release is archived in
Software Heritage: swh:1:rel:97783b766303f021871e13773831a286f7779421 —
the exact release bytes resolve from that identifier alone.

- `validation/REVIEWER-GUIDE.md` — the reviewer guide: three time
  shapes (a 30-minute challenge, a half-day coding pilot, a full
  content panel), the questions every review should answer, and the
  return shape.
- `validation/extension-2026-12-20/` — the validation extension: six
  further scoring fixtures with hand-derived expected outputs, three
  refusal fixtures, an independent recount that recomputes each
  fixture separately from the scorer, and a one-case worked example
  a stranger can replay byte for byte.

Proposed, not validated. Dissent is a result and is kept. No
affiliation or credentials are claimed, and none are asked of a
reviewer beyond stating a role and any conflicts.
