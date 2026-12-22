#!/usr/bin/env python3
"""Independent recount for the 2026-12-20 SIMI-MG validation extension.

Recomputes each scoring fixture's rule class and strict adherence from
the CSVs with logic written separately from the Rust scorer, then
compares against the scorer's stored expected JSON. Refusal fixtures
must have no expected JSON. Exit 0 only if every comparison matches.
"""
import csv, json, sys
from pathlib import Path

HERE = Path(__file__).parent

# Hand-derived expectations, written before the scorer was run on
# these fixtures (derivation in RECORD.md of this extension).
EXPECTED = {
    "solo-adhered":            ("confirmed_uninterrupted", 1, 1),
    "solo-lapsed":             ("broken", 0, 1),
    "partial-breaks":          ("broken", 1, 2),
    "exception-plus-adhered":  ("confirmed_uninterrupted", 1, 1),
    "attrition-after-lapse":   ("broken", 0, 1),
    "flagged-adhered":         ("confirmed_uninterrupted", 1, 1),
}
REFUSALS = ["bad-outcome-token", "inverted-window", "bad-flag-value"]
NEUTRAL = {"not_eligible", "justified_exception"}

def recount(name):
    fx = HERE / "fixtures" / name
    cohort = {r["rule_id"]: r for r in csv.DictReader(open(fx / "cohort.csv"))}
    obs = list(csv.DictReader(open(fx / "observations.csv")))
    assert len(cohort) == 1, "extension fixtures are single-rule by design"
    cells = {int(o["opportunity"]): o["outcome"] for o in obs}
    rule = next(iter(cohort.values()))
    coded = [cells.get(i) for i in range(int(rule["first_opportunity"]), int(rule["last_opportunity"]) + 1)]
    coded = [c for c in coded if c is not None]
    if "lapsed" in coded or "partial" in coded:
        cls = "broken"
    elif "adhered" in coded and all(c in NEUTRAL or c == "adhered" for c in coded):
        cls = "confirmed_uninterrupted"
    else:
        cls = "indeterminate"
    eligible = [c for c in coded if c not in NEUTRAL and c != "attrited"]
    num = sum(1 for c in eligible if c == "adhered")
    return cls, num, len(eligible)

def main():
    fails = 0
    for name, exp in EXPECTED.items():
        got = recount(name)
        stored = json.load(open(HERE / "expected" / f"{name}.json"))
        from_scorer = (stored["rules"][0]["class"],
                       stored["strict_cell_adherence"]["numerator"],
                       stored["strict_cell_adherence"]["denominator"])
        ok = got == exp == from_scorer
        print(f"{name}: hand={exp} recount={got} scorer={from_scorer} {'MATCH' if ok else 'MISMATCH'}")
        fails += 0 if ok else 1
    for name in REFUSALS:
        exists = (HERE / "expected" / f"{name}.json").exists()
        print(f"{name}: refusal, expected-json-present={exists} {'MATCH' if not exists else 'MISMATCH'}")
        fails += 1 if exists else 0
    print(f"{'ALL MATCH' if fails == 0 else f'{fails} MISMATCHES'}")
    return 1 if fails else 0

if __name__ == "__main__":
    sys.exit(main())
