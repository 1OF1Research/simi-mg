# Independent reviewer guide

Time shapes: 30-minute challenge (spec §1, §6, §8, §9, §11 + one fixture replay), half-day coding pilot (24 synthetic cells), or full content panel (questionnaire). Reviewers may be participants, clinicians, pharmacists, language/disability specialists, or measurement researchers; state role and conflicts, not credentials you do not hold. Dissent is a result and is kept verbatim with permission.

Read first: SIMI-MG-SPEC.md in the v0.1.0 release. The claim to test is narrow: linked rules with visible denominators reveal persistence that per-occasion rates cannot, and critical flags stay noncompensable. It is not a composite, cutoff, safety certification, or health-outcome claim.

Questions every review should answer:
1. Is the need real, or does a named existing measure already report linked-rule persistence, sharp bounds, coverage, and noncompensable flags together? Cite it.
2. Which of the 22 dimensions overlap, burden coders, or should be cut? Which missing conduct matters more?
3. Are anchors (Appendix A) judgeable from the stated source? Mark any cell requiring inferred emotion, unavailable records, or unqualified judgment.
4. Attack the arithmetic: partial breaks strict persistence; missing blocks confirmation; attrition is structurally nonconfirmable; upper bound excludes nonconfirmable rules. Give a counterexample if one exists.
5. Attack gaming: rule splitting, easy windows, inflated ineligibility/exceptions, omitted flags, training on the test. Which defense is theatre?
6. What would make you refuse to use it? What smallest prospective study would change your mind?
7. Language and access: where do anchors change meaning across language, reading level, or access mode?

Replay: `cargo test --offline` in the instrument; `python3 test_reliability.py` and `python3 reliability.py synthetic-ratings.csv` here. Report exact version, hashes, commands, and any mismatch. Synthetic agreement numbers demonstrate code only.

Return shape: role/conflicts; verdict per question; fatal / major / minor faults with cell or section pointers; proposed cuts; whether you would double-code a pilot. No personal case material, please.
