use std::process::{Command, Output};
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_simi-mg")).args(args).output().unwrap()
}
fn fixture(name: &str) -> Output {
    let b = format!("{}/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    run(&["score","--cohort",&format!("{b}/cohort.csv"),
          "--observations",&format!("{b}/observations.csv")])
}
fn ok(name: &str) -> String {
    let o = fixture(name);
    assert!(o.status.success(), "{name}: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).unwrap()
}
#[test] fn same_eight_persists() {
    let s = ok("same-eight");
    assert!(s.contains("\"confirmed_uninterrupted\":8,\"broken\":2,\"indeterminate\":0"));
    assert!(s.contains("\"strict_cell_adherence\":{\"numerator\":40,\"denominator\":50"));
}
#[test] fn disjoint_lapses_leave_none() {
    assert!(ok("disjoint-lapses").contains("\"confirmed_uninterrupted\":0,\"broken\":10"));
}
#[test] fn different_pairs_need_not_be_disjoint() {
    // (1,2)(1,3)(1,4)(1,5)(1,6): five different pairs, rules 7-10 persist.
    assert!(ok("counterexample").contains("\"confirmed_uninterrupted\":4,\"broken\":6"));
}
#[test] fn marginal_bounds_span_zero_to_eight() {
    let o = run(&["bounds","--n","10","--lapses","2,2,2,2,2"]);
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(o.status.success());
    assert!(s.contains("\"occasion\":5,\"lapses\":2,\"uninterrupted_min\":0,\"uninterrupted_max\":8"));
}
#[test] fn hostile_mixed_keeps_denominators_visible() {
    let s = ok("hostile-mixed");
    // a confirmed; c broken (partial); b missing, d attrited, e never eligible, f unknown.
    assert!(s.contains("\"confirmed_uninterrupted\":1,\"broken\":1,\"indeterminate\":4"));
    assert!(s.contains("\"missing_cells\":1"));
    // Sharp bound: b (missing) and f (unknown) could still confirm;
    // d (attrited) and e (never eligible) never can. Upper is 3/6, not 5/6.
    assert!(s.contains("\"indeterminate_potentially_confirmable\":2,\"indeterminate_structurally_nonconfirmable\":2"));
    assert!(s.contains("\"gate_status\":\"critical_flag_present\",\"flagged_cells\":1,\"flagged_rules\":1"));
    assert!(s.contains("\"flagged_cell_ids\":[{\"rule_id\":\"c\",\"opportunity\":1}]"));
    assert!(s.contains("\"logical_upper\":{\"numerator\":3,\"denominator\":6"));
    assert!(s.contains("\"composite\":null"));
}
#[test] fn all_missing_scores_no_fake_zero_adherence() {
    let s = ok("all-missing");
    assert!(s.contains("\"denominator\":0,\"decimal\":null"));
    assert!(s.contains("\"indeterminate\":2"));
}
#[test] fn row_order_does_not_change_output() {
    assert_eq!(ok("ordered"), ok("reordered"));
}
#[test] fn malformed_inputs_fail_closed() {
    for name in ["duplicate","extra-rule","extra-opportunity","empty-cohort",
                 "attrition-reversal","invalid-dimension"] {
        let o = fixture(name);
        assert_eq!(o.status.code(), Some(2), "{name} must fail");
        assert!(o.stdout.is_empty(), "{name} must print no score");
    }
}
#[test] fn bounds_reject_impossible_counts() {
    assert_eq!(run(&["bounds","--n","10","--lapses","11"]).status.code(), Some(2));
    assert_eq!(run(&["bounds","--n","0","--lapses","0"]).status.code(), Some(2));
}
#[test] fn sampling_interval_is_opt_in_and_labelled() {
    assert!(ok("same-eight").contains("\"complete_case_sampling_interval\":null"));
    let b = format!("{}/fixtures/same-eight", env!("CARGO_MANIFEST_DIR"));
    let o = run(&["score","--cohort",&format!("{b}/cohort.csv"),
        "--observations",&format!("{b}/observations.csv"),"--sampling-interval"]);
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(s.contains("caller-asserted, not checked"));
}

// Hand-calculated sharp-bound regressions (spec section 6). Bounds are
// C/N to (C + I_potential)/N; structurally nonconfirmable rules are
// reported separately and never enter the upper bound.
#[test] fn all_not_eligible_can_never_confirm() {
    // 2 rules, every cell not_eligible: C0 B0 I2, potential 0, nonconfirmable 2.
    let s = ok("all-not-eligible");
    assert!(s.contains("\"confirmed_uninterrupted\":0,\"broken\":0,\"indeterminate\":2,\"indeterminate_potentially_confirmable\":0,\"indeterminate_structurally_nonconfirmable\":2"));
    assert!(s.contains("\"logical_lower\":{\"numerator\":0,\"denominator\":2,\"decimal\":0.000000},\"logical_upper\":{\"numerator\":0,\"denominator\":2"));
}
#[test] fn all_justified_exception_can_never_confirm() {
    // 1 rule, exceptions only: no adherence, nothing to resolve. Bounds 0 to 0.
    let s = ok("all-justified-exception");
    assert!(s.contains("\"indeterminate\":1,\"indeterminate_potentially_confirmable\":0,\"indeterminate_structurally_nonconfirmable\":1"));
    assert!(s.contains("\"logical_upper\":{\"numerator\":0,\"denominator\":1"));
}
#[test] fn one_adhered_plus_neutral_confirms() {
    // adhered + not_eligible + justified_exception: confirmed. Bounds 1 to 1.
    let s = ok("one-adhered-plus-neutral");
    assert!(s.contains("\"confirmed_uninterrupted\":1,\"broken\":0,\"indeterminate\":0"));
    assert!(s.contains("\"logical_lower\":{\"numerator\":1,\"denominator\":1,\"decimal\":1.000000},\"logical_upper\":{\"numerator\":1,\"denominator\":1"));
    assert!(s.contains("\"gate_status\":\"no_critical_flag_in_coded_cells\""));
}
#[test] fn missing_could_resolve_either_way() {
    // a adhered+missing, b not_eligible+missing (missing could be the first
    // adherence): both potentially confirmable. Bounds 0/2 to 2/2.
    let s = ok("missing-could-resolve");
    assert!(s.contains("\"indeterminate\":2,\"indeterminate_potentially_confirmable\":2,\"indeterminate_structurally_nonconfirmable\":0"));
    assert!(s.contains("\"logical_upper\":{\"numerator\":2,\"denominator\":2"));
}
#[test] fn unknown_could_resolve_either_way() {
    let s = ok("unknown-either-way");
    assert!(s.contains("\"indeterminate_potentially_confirmable\":1,\"indeterminate_structurally_nonconfirmable\":0"));
    assert!(s.contains("\"logical_lower\":{\"numerator\":0,\"denominator\":1,\"decimal\":0.000000},\"logical_upper\":{\"numerator\":1,\"denominator\":1"));
}
#[test] fn attrition_before_adherence_can_never_confirm() {
    // not_eligible, then attrited: coded attrition blocks confirmation. 0 to 0.
    let s = ok("attrition-before-adherence");
    assert!(s.contains("\"indeterminate_potentially_confirmable\":0,\"indeterminate_structurally_nonconfirmable\":1"));
    assert!(s.contains("\"logical_upper\":{\"numerator\":0,\"denominator\":1"));
}
#[test] fn sharp_bound_mixed_interactions() {
    // r1 confirmed, r2 broken, r3 missing (potential), r4 unknown then
    // attrited (nonconfirmable: attrition wins), r5 neutral only
    // (nonconfirmable), r6 unknown plus neutral (potential).
    // C1 B1 I4, potential 2, nonconfirmable 2, bounds 1/6 to 3/6.
    let s = ok("sharp-bound-mixed");
    assert!(s.contains("\"confirmed_uninterrupted\":1,\"broken\":1,\"indeterminate\":4,\"indeterminate_potentially_confirmable\":2,\"indeterminate_structurally_nonconfirmable\":2"));
    assert!(s.contains("\"logical_lower\":{\"numerator\":1,\"denominator\":6,\"decimal\":0.166667},\"logical_upper\":{\"numerator\":3,\"denominator\":6,\"decimal\":0.500000}"));
    assert!(s.contains("\"rule_id\":\"r4\",\"dimension\":\"timing\",\"class\":\"indeterminate\",\"indeterminate_kind\":\"structurally_nonconfirmable\""));
}
#[test] fn golden_outputs_match_exact_bytes() {
    for name in ["same-eight","disjoint-lapses","counterexample","hostile-mixed",
                 "all-missing","ordered","reordered","all-not-eligible",
                 "all-justified-exception","one-adhered-plus-neutral",
                 "missing-could-resolve","unknown-either-way",
                 "attrition-before-adherence","sharp-bound-mixed"] {
        let golden = std::fs::read_to_string(
            format!("{}/golden/{name}.json", env!("CARGO_MANIFEST_DIR"))).unwrap();
        assert_eq!(ok(name), golden, "{name} drifted from its golden output");
    }
    let o = run(&["bounds","--n","10","--lapses","2,2,2,2,2"]);
    let golden = std::fs::read_to_string(
        format!("{}/golden/bounds-10-2x5.json", env!("CARGO_MANIFEST_DIR"))).unwrap();
    assert_eq!(String::from_utf8(o.stdout).unwrap(), golden);
}
