//! Property tests (proptest): scenario model invariants.
//! Run: cargo test --test property
use proptest::prelude::*;
use std::collections::HashMap;
use taiwan_water_hub::scenario::simulate;

fn q(pairs: &[(&str, String)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Valid parameters: series length days+1, storage always in
    /// 0..=100, result explicitly hypothetical and non-official.
    #[test]
    fn simulate_invariants(
        initial in 0.0f64..100.0, inflow in 0.0f64..5.0,
        outflow in 0.0f64..5.0, days in 1u32..365,
    ) {
        let v = simulate(&q(&[
            ("initial_storage_pct", initial.to_string()),
            ("daily_inflow_pct", inflow.to_string()),
            ("daily_outflow_pct", outflow.to_string()),
            ("days", days.to_string()),
        ]));
        prop_assert_eq!(&v["status"], "ok");
        prop_assert_eq!(&v["hypothetical"], true);
        prop_assert_eq!(&v["official"], false);
        let series = v["series"].as_array().unwrap();
        prop_assert_eq!(series.len(), (days + 1) as usize);
        for point in series {
            let s = point["storage_pct"].as_f64().unwrap();
            prop_assert!((0.0..=100.0).contains(&s), "storage {s} out of range");
        }
    }

    /// Missing physical parameters are cannot_judge, never defaulted.
    #[test]
    fn missing_params_cannot_judge(initial in 0.0f64..100.0) {
        let v = simulate(&q(&[("initial_storage_pct", initial.to_string())]));
        prop_assert_eq!(&v["status"], "cannot_judge");
    }

    /// Arbitrary parameter strings never panic.
    #[test]
    fn arbitrary_params_never_panic(
        a in ".{0,20}", b in ".{0,20}", c in ".{0,20}", d in ".{0,20}",
    ) {
        let v = simulate(&q(&[
            ("initial_storage_pct", a), ("daily_inflow_pct", b),
            ("daily_outflow_pct", c), ("days", d),
        ]));
        prop_assert!(v["status"] == "ok" || v["status"] == "cannot_judge");
    }
}
