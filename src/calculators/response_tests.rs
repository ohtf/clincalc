// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Synthetic JSON cases exercising the engine as seen by downstream callers.
//! Check reported units, precision and classifications together. Reference
//! intervals here are reporting contracts, not universal diagnostic cut-offs.

use crate::{CalculationResponse, get};
use serde_json::{Value, json};

fn run(name: &str, input: Value) -> CalculationResponse {
    get(name)
        .unwrap()
        .calculate(&input)
        .unwrap_or_else(|e| panic!("{name} {input}: {e}"))
}

fn rejects(name: &str, input: Value) {
    assert!(
        get(name).unwrap().calculate(&input).is_err(),
        "{name} accepted {input}"
    );
}

#[test]
fn positional_values_cannot_supply_named_observations() {
    // H002/H004/H014: these lengths and types match the field declarations.
    // Without a shape check, [80] yields an initial heparin bolus.
    rejects("heparin_nomogram", json!([80]));
    rejects("heparin_nomogram", json!([80, 1.1, 18]));
    rejects("centor", json!([25, false, true, false, true, true]));
    rejects("nexus", json!([false, false, false, false, false]));
    rejects("curb65", json!([false, 5, 16, 120, 80, 40]));

    // Vectors of answers and medication lists remain valid in named fields.
    assert_eq!(run("gad7", json!({"responses":[0,0,0,0,0,0,0]})).result, 0);
    run("acmi", json!({"medications":[]}));
}

#[test]
fn nested_objects_also_require_field_names() {
    let dates = json!({
        "last_menstrual_period":{"year":2026,"month":1,"day":2},
        "reference_date":{"year":2026,"month":2,"day":1}
    });
    assert_eq!(run("gestational_age", dates.clone()).result, "4w2d");
    for field in ["last_menstrual_period", "reference_date"] {
        let mut input = dates.clone();
        input[field] = json!([2026, 1, 2]);
        rejects("gestational_age", input);
    }
    let regions: Value = serde_json::from_str(include_str!("../../examples/pasi.json")).unwrap();
    run("pasi", regions.clone());
    for field in ["head_and_neck", "upper_limbs", "trunk", "lower_limbs"] {
        let mut input = regions.clone();
        input[field] = json!([1, 2, 2, 1]);
        rejects("pasi", input);
    }
    let mut stroke: Value =
        serde_json::from_str(include_str!("../../examples/nihss.json")).unwrap();
    stroke["unscored_explanations"] = Value::Null;
    run("nihss", stroke.clone());
    stroke["unscored_explanations"] = json!([null, null, null, null, null, null]);
    rejects("nihss", stroke);
}

#[test]
fn null_under_an_enum_name_is_not_an_observation() {
    // H002/H004: Serde can read {"normal": null} as the string "normal".
    let mut stroke: Value =
        serde_json::from_str(include_str!("../../examples/nihss.json")).unwrap();
    stroke["dysarthria"] = json!("normal");
    assert_eq!(run("nihss", stroke.clone()).result, 8);
    stroke["dysarthria"] = json!({"normal": null});
    rejects("nihss", stroke);

    rejects("acmi", json!({"medications": [{"amantadine": null}]}));
    rejects(
        "ag_ratio",
        json!({"total_protein": 70, "albumin": 35, "unit": {"g/L": null}}),
    );
    rejects(
        "oxygenation_index",
        json!({"mean_airway_pressure_cm_h2o": 12, "fio2_fraction": 0.5,
               "pao2": {"value": 60, "unit": {"kpa": null}}}),
    );
}

#[test]
fn explicit_nulls_cannot_select_a_different_calculation() {
    // H002/H004: null pairs previously selected the pre-endoscopy score
    // or silently treated the measurements as having matching units.
    let mut rockall = json!({"age":41,"systolic_bp_mm_hg":130,"heart_rate_bpm":80,
        "comorbidity":"nil_major"});
    let initial = run("rockall", rockall.clone());
    assert_eq!(initial.result, 0);
    assert_eq!(initial.working["score_kind"], "PreEndoscopy");
    rockall["diagnosis"] = Value::Null;
    rejects("rockall", rockall.clone());
    rockall["major_stigmata_of_recent_haemorrhage"] = Value::Null;
    rejects("rockall", rockall.clone());
    rockall["diagnosis"] = json!("upper_gi_malignancy");
    rockall["major_stigmata_of_recent_haemorrhage"] = json!(true);
    let full = run("rockall", rockall);
    assert_eq!(full.result, 4);
    assert_eq!(full.working["score_kind"], "Full");

    let mut sodium = json!({"urine_sodium":10,"plasma_sodium":140,
        "urine_creatinine":15,"plasma_creatinine":100,
        "urine_creatinine_unit":null,"plasma_creatinine_unit":null});
    rejects("fena", sodium.clone());
    let mut matching = sodium.clone();
    matching
        .as_object_mut()
        .unwrap()
        .retain(|_, v| !v.is_null());
    let legacy = run("fena", matching);
    assert_eq!(legacy.result, "47.62");
    assert!(
        legacy.working["unit_assumption"]
            .as_str()
            .unwrap()
            .contains("creatinine")
    );
    sodium["urine_creatinine_unit"] = json!("mmol_l");
    sodium["plasma_creatinine_unit"] = json!("umol_l");
    assert_eq!(run("fena", sodium).result, "0.05");

    let mut urea = json!({"urine_urea":240,"plasma_urea":28,
        "urine_creatinine":10,"plasma_creatinine":250,
        "urine_creatinine_unit":"mmol_l","plasma_creatinine_unit":"umol_l",
        "urine_urea_unit":null,"plasma_urea_unit":null});
    rejects("feurea", urea.clone());
    let mut matching = urea.clone();
    matching
        .as_object_mut()
        .unwrap()
        .retain(|_, v| !v.is_null());
    let legacy = run("feurea", matching);
    assert_eq!(legacy.result, "21.4");
    let assumption = legacy.working["unit_assumption"].as_str().unwrap();
    assert!(assumption.contains("urea nitrogen"));
    assert!(!assumption.contains("creatinine"));
    urea["urine_urea_unit"] = json!("mmol_l");
    urea["plasma_urea_unit"] = json!("urea_nitrogen_mg_dl");
    assert_eq!(run("feurea", urea).result, "60.0");
}

// Build a complete request for scores with a checklist of binary findings.
// A misspelled or removed field must fail rather than create a new JSON key.
fn checklist(name: &str, present: &[&str]) -> Value {
    let schema = get(name).unwrap().input_schema();
    let mut v = json!({});
    for (k, p) in schema["properties"].as_object().unwrap() {
        if p["type"] == "boolean" {
            v[k] = json!(false);
        }
    }
    for &field in present {
        assert_eq!(v[field], false, "{name}: {field}");
        v[field] = json!(true);
    }
    v
}

#[test]
fn declared_adult_limits_also_apply_outside_the_gui() {
    // H003: serde accepts out-of-schema ages that fit into a u8.
    for name in [
        "fib4",
        "heart",
        "cha2ds2_va",
        "cha2ds2vasc",
        "findrisc",
        "charlson",
        "padua",
        "timi",
        "egfr",
        "cockcroft_gault",
    ] {
        let mut request = checklist(name, &[]);
        let extra = match name {
            "fib4" => json!({"alt":25,"ast":20,"platelets":200}),
            "heart" => {
                json!({"ecg":"normal","history":"slightly_suspicious","risk_factors":"none","troponin":"normal"})
            }
            "cha2ds2vasc" => json!({"sex":"male"}),
            "findrisc" => json!({"bmi":25,"family_history":"none","sex":"male","waist_cm":90}),
            "egfr" => json!({"creatinine":1,"creatinine_unit":"mg/dL","sex":"male"}),
            "cockcroft_gault" => {
                json!({"creatinine":1,"creatinine_unit":"mg/dL","sex":"male","weight_kg":70})
            }
            _ => json!({}),
        };
        request
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        for age in [17, 18, 120, 121] {
            request["age"] = json!(age);
            if (18..=120).contains(&age) {
                run(name, request.clone());
            } else {
                rejects(name, request.clone());
            }
        }
    }
}

#[test]
fn canadian_ct_head_high_risk_criteria_act_independently() {
    let name = "canadian_ct_head";
    for field in [
        "gcs_below_15_at_2_hours",
        "suspected_open_or_depressed_skull_fracture",
        "sign_of_basal_skull_fracture",
        "vomiting_2_or_more_episodes",
        "age_65_or_over",
    ] {
        let r = run(name, checklist(name, &[field]));
        assert_eq!(r.working["risk_level"], "high", "{field}");
        assert!(r.interpretation.contains("CT head recommended"));
    }
}

#[test]
fn alvarado_double_weights_and_bands() {
    // Alvarado 1986: RLQ tenderness and leucocytosis each contribute two.
    let name = "alvarado";
    assert_eq!(run(name, checklist(name, &["leukocytosis"])).result, 2);
    let fields = [
        "rlq_tenderness",
        "leukocytosis",
        "migration_to_rlq",
        "anorexia",
        "fever",
        "left_shift",
        "rebound_tenderness",
    ];
    for (count, score, band) in [
        (1, 2, "unlikely"),
        (2, 4, "unlikely"),
        (3, 5, "possible"),
        (4, 6, "possible"),
        (5, 7, "probable"),
        (6, 8, "probable"),
        (7, 9, "very_probable"),
    ] {
        let r = run(name, checklist(name, &fields[..count]));
        assert_eq!(r.result, score);
        assert_eq!(r.working["probability_band"], band);
    }
}

#[test]
fn syncope_score_and_thirty_day_rate_agree() {
    // Thiruganasambandamoorthy et al., 2020 validation cohort, table 3.
    let name = "canadian_syncope_risk";
    let findings = [
        "systolic_bp_under_90_or_over_180",
        "qrs_duration_over_130ms",
        "history_of_heart_disease",
    ];
    for (n, score, band, rate) in [
        (1, 2, "medium", "8%"),
        (2, 3, "medium", "8%"),
        (3, 4, "high", "19%"),
    ] {
        let r = run(name, checklist(name, &findings[..n]));
        assert_eq!(r.working["total_score"], score);
        assert_eq!(r.working["risk_level"], band);
        assert_eq!(r.working["thirty_day_serious_outcome_rate"], rate);
        assert!(r.interpretation.contains(rate));
    }
}

#[test]
fn paediatric_shock_index_changes_population_at_birthdays() {
    // SIPA thresholds for ages 4-6, 7-12 and 13-16 (PMID 27814956).
    for (age, threshold) in [(4, 1.22), (7, 1.0), (13, 0.9), (17, 0.9)] {
        for hr in [80, 130] {
            let r = run(
                "shock_index",
                json!({"age_years":age,"heart_rate_bpm":hr,"systolic_bp_mmhg":100}),
            );
            assert_eq!(r.working["threshold"], threshold);
            assert_eq!(r.working["population"] == "adult", age == 17);
            assert_eq!(r.working["elevated"], hr == 130);
            assert!(r.interpretation.contains(if hr == 130 {
                ": elevated"
            } else {
                ": not elevated"
            }));
        }
    }
}

#[test]
fn winters_formula_includes_the_upper_limit() {
    // Expected PaCO2 = 1.5 × 12 + 8 = 26 ± 2 mmHg.
    for (measured, verdict) in [
        (28, "appropriate_compensation"),
        (29, "concurrent_respiratory_acidosis"),
    ] {
        let r = run(
            "winters_formula",
            json!({"bicarbonate_mmol_l":12,"measured_paco2_mmhg":measured}),
        );
        assert_eq!(r.working["verdict"], verdict);
    }
}

#[test]
fn osmolar_gap_elevation_starts_above_ten() {
    // 2 × 140 + 5 + 5 = 290 mOsm/kg.
    for measured in [300.0, 300.01, 301.0] {
        let r = run(
            "serum_osmolality",
            json!({"sodium_mmol_l":140,"glucose_mmol_l":5,"urea_mmol_l":5,"measured_osmolality_mosm_kg":measured}),
        );
        assert_eq!(r.working["osmolar_gap_elevated"], measured > 300.0);
        assert!(r.interpretation.contains(if measured == 300.0 {
            "not elevated"
        } else {
            "(elevated"
        }));
        if measured == 300.01 {
            assert_eq!(r.working["osmolar_gap_mosm_kg"], 10.01);
            assert!(r.interpretation.contains("gap 10.01 mOsm/kg"));
        }
    }
}

#[test]
fn protein_ratio_uses_derived_globulin() {
    let panel = |albumin: f64| json!({"total_protein":70,"albumin":albumin,"unit":"g/L"});
    for (albumin, ratio, band) in [
        (35.0, 1.0, "within"),
        (50.0, 2.5, "within"),
        (51.0, 2.68, "above"),
        (10.0, 0.17, "below"),
    ] {
        let r = run("ag_ratio", panel(albumin));
        assert_eq!(r.result, ratio);
        assert_eq!(r.working["globulin"], 70.0 - albumin);
        assert!(r.working["band"].as_str().unwrap().starts_with(band));
    }
    rejects("ag_ratio", panel(1.0));
}

#[test]
fn protein_ratio_keeps_units_on_globulin_and_preserves_the_display_band() {
    // H006/H008. Park et al. (2020): albumin / (total protein - albumin).
    // A/G is dimensionless in both systems. The historical grouping is
    // descriptive only; local laboratory intervals vary (Sharma et al., 2024).
    for (total, albumin, unit, globulin, ratio, band) in [
        (70.0, 34.99, "g/L", 35.01, 0.999, "below"),
        (70.0, 50.01, "g/L", 19.99, 2.502, "above"),
        (7.0, 3.499, "g/dL", 3.501, 0.999, "below"),
        (7.0, 5.001, "g/dL", 1.999, 2.502, "above"),
        (6.3, 4.5, "g/dL", 1.8, 2.5, "within"),
        (63.0, 45.0, "g/L", 18.0, 2.5, "within"),
        (5.81, 4.15, "g/dL", 1.66, 2.5, "within"),
        (58.1, 41.5, "g/L", 16.6, 2.5, "within"),
    ] {
        let input = json!({"total_protein":total,"albumin":albumin,"unit":unit});
        let r = run("ag_ratio", input.clone());
        assert_eq!(r.result, ratio, "{input}");
        assert_eq!(r.working["globulin"], globulin);
        assert_eq!(r.working["globulin_unit"], unit);
        assert!(!r.working.contains_key("unit"));
        assert!(r.working["band"].as_str().unwrap().starts_with(band));
        assert!(r.interpretation.contains(&format!("A/G ratio {ratio}.")));
        assert!(r.interpretation.contains("laboratory"));
        assert!(
            r.to_summary_text(&input)
                .contains(&format!("\nResult: A/G ratio = {ratio}\n"))
        );
    }
    let r = run(
        "ag_ratio",
        json!({"total_protein":70,"albumin":69.999,"unit":"g/L"}),
    );
    assert_eq!(r.working["globulin"], 0.001);
}

#[test]
fn fractional_excretion_preserves_the_band_and_percentage_in_copies() {
    // H002/H008/H013: urine creatinine in mmol/L, plasma in µmol/L.
    // FENa = urine sodium / 70 and FEUrea = urine urea / 4 here.
    let check = |name: &str, input: Value, expected: &str, category: &str| {
        let r = run(name, input.clone());
        assert_eq!(r.result, expected, "{input}");
        assert_eq!(r.working[&format!("{name}_percent")], expected);
        assert_eq!(r.working["category"], category);
        assert!(!r.working.contains_key("unit_assumption"));
        assert!(r.interpretation.contains(&format!("{expected}%")));
        assert!(r.interpretation.contains("diuretics"));
        assert!(r.interpretation.contains("cannot establish the cause"));
        assert!(
            r.to_summary_text(&input)
                .contains(&format!("\nResult: {expected} %\n"))
        );
    };
    for (urine, result, category) in [
        (0.07, "0.001", "pre_renal"),
        (69.93, "0.999", "pre_renal"),
        (70.0, "1.00", "indeterminate"),
        (140.0, "2.00", "indeterminate"),
        (140.07, "2.001", "intrinsic"),
        (7000.07, "100.001", "check_inputs"),
    ] {
        check(
            "fena",
            json!({"urine_sodium":urine,"plasma_sodium":140,
            "urine_creatinine":10,"plasma_creatinine":200,
            "urine_creatinine_unit":"mmol_l","plasma_creatinine_unit":"umol_l"}),
            result,
            category,
        );
    }
    for (urine, result, category) in [
        (0.04, "0.01", "pre_renal"),
        (139.96, "34.99", "pre_renal"),
        (140.0, "35.0", "indeterminate"),
        (199.96, "49.99", "indeterminate"),
        (200.0, "50.0", "intrinsic"),
        (400.04, "100.01", "check_inputs"),
    ] {
        check(
            "feurea",
            json!({"urine_urea":urine,"plasma_urea":28,
            "urine_urea_unit":"mmol_l","plasma_urea_unit":"urea_nitrogen_mg_dl",
            "urine_creatinine":10,"plasma_creatinine":250,
            "urine_creatinine_unit":"mmol_l","plasma_creatinine_unit":"umol_l"}),
            result,
            category,
        );
    }
}

#[test]
fn fractional_excretion_recognises_exact_decimal_cutoffs_after_conversion() {
    // Rounding the products in binary can move a decimal result just
    // across a boundary even before choosing display precision.
    for (sodium, urine_cr, result) in [(75.6, 2.7, "1.00"), (39.2, 0.7, "2.00")] {
        let r = run(
            "fena",
            json!({"urine_sodium":sodium,"plasma_sodium":140,
            "urine_creatinine":urine_cr,"plasma_creatinine":50,
            "urine_creatinine_unit":"mmol_l","plasma_creatinine_unit":"umol_l"}),
        );
        assert_eq!(r.working["category"], "indeterminate");
        assert_eq!(r.result, result);
    }
    for (plasma_cr, result, category) in
        [(161, "35.0", "indeterminate"), (230, "50.0", "intrinsic")]
    {
        let r = run(
            "feurea",
            json!({"urine_urea":350,"plasma_urea":10,
            "urine_creatinine":16.1,"plasma_creatinine":plasma_cr,
            "urine_creatinine_unit":"mmol_l","plasma_creatinine_unit":"umol_l"}),
        );
        assert_eq!(r.working["category"], category);
        assert_eq!(r.result, result);
    }
}

#[test]
fn bun_ratio_divides_by_creatinine_in_mg_dl() {
    let panel = |urea: f64, creatinine: f64| {
        json!({"urea":urea,"urea_unit":"mg/dL",
        "creatinine":creatinine,"creatinine_unit":"mg/dL"})
    };
    for (bun, cr, expected, pattern) in [
        (30.0, 1.5, 20.0, "typical"),
        (31.0, 1.5, 20.7, "prerenal"),
        (12.0, 1.6, 7.5, "low"),
    ] {
        let r = run("bun_creatinine_ratio", panel(bun, cr));
        assert_eq!(r.result, expected);
        assert_eq!(r.working["creatinine_mg_dl"], cr);
        assert!(r.working["pattern"].as_str().unwrap().starts_with(pattern));
    }
    rejects("bun_creatinine_ratio", panel(10.0, 0.01));
}

#[test]
fn transferrin_saturation_is_a_percentage_of_binding_capacity() {
    let panel = |iron| json!({"serum_iron":iron,"tibc":200,"unit":"ug/dL"});
    for (iron, percent, band) in [
        (39, 19.5, "low"),
        (40, 20.0, "within"),
        (90, 45.0, "within"),
        (91, 45.5, "raised"),
        (200, 100.0, "raised"),
    ] {
        let r = run("transferrin_saturation", panel(iron));
        assert_eq!(r.result, percent);
        assert!(r.working["band"].as_str().unwrap().starts_with(band));
    }
    rejects("transferrin_saturation", panel(1));
    rejects("transferrin_saturation", panel(201));
}

#[test]
fn potassium_contributes_to_the_anion_gap_when_supplied() {
    // 140 + 4 - chloride - 24. No albumin correction.
    let panel = |chloride: f64| {
        json!({"sodium_mmol_l":140,"potassium_mmol_l":4,
        "chloride_mmol_l":chloride,"bicarbonate_mmol_l":24})
    };
    for (chloride, gap, band) in [
        (112.5, 7.5, "low"),
        (112.0, 8.0, "normal/reference-range"),
        (104.0, 16.0, "normal/reference-range"),
        (103.5, 16.5, "raised"),
    ] {
        let r = run("anion_gap", panel(chloride));
        assert_eq!(r.result, gap);
        assert_eq!(r.working["band"], band);
        assert_eq!(r.working["includes_potassium"], true);
    }
    rejects("anion_gap", panel(161.0));
}

#[test]
fn pleural_ratios_require_strict_excess() {
    // Light's criteria: 30/60 = 0.5, 120/200 = 0.6 and 120 = 2/3 of 180.
    let r = run(
        "lights_criteria",
        json!({"pleural_fluid_protein":30,"serum_protein":60,
        "pleural_fluid_ldh_iu_l":120,"serum_ldh_iu_l":200,"serum_ldh_upper_limit_of_normal_iu_l":180}),
    );
    assert_eq!(r.result, false);
    assert_eq!(r.working["protein_ratio"], 0.5);
    assert_eq!(r.working["ldh_ratio"], 0.6);
    for key in [
        "protein_ratio_criterion",
        "ldh_ratio_criterion",
        "ldh_absolute_criterion",
    ] {
        assert_eq!(r.working[key], false);
    }
}

#[test]
fn uk_units_distinguish_consumed_servings_from_weekly_servings() {
    // 2 × 500 mL at 4% = 40 mL ethanol, 31.56 g at 0.789 g/mL,
    // 220.92 kcal at 7 kcal/g. UK CMO guideline: at most 14 units/week.
    let drink = |abv, weekly| json!({"volume_ml":500,"abv_percent":abv,"servings":2,"servings_per_week":weekly});
    for weekly in [7, 8] {
        let r = run("alcohol_units", drink(4, weekly));
        assert_eq!(r.result, 4.0);
        assert_eq!(r.working["ethanol_g"], 31.6);
        assert_eq!(r.working["alcohol_kcal"], 221);
        assert_eq!(r.working["weekly_units"], 2.0 * f64::from(weekly));
        assert_eq!(r.interpretation.contains("above"), weekly > 7);
    }
    assert_eq!(run("alcohol_units", drink(80, 1)).result, 80.0);
    rejects("alcohol_units", drink(81, 1));
    rejects("alcohol_units", drink(4, -1));
}

#[test]
fn water_deficit_reports_litres() {
    // Yun et al.: 70 × 0.6 × (156/140 - 1) = 4.8 L.
    let r = run(
        "free_water_deficit",
        json!({"assessment_context":"adult_with_hypernatraemia",
        "weight_kg":70,"total_body_water_fraction":0.6,"current_sodium_mmol_l":156,"target_sodium_mmol_l":140}),
    );
    assert_eq!(r.result, 4.8);
    assert!(r.interpretation.contains("4.8 L"));
}

#[test]
fn predicted_sodium_change_retains_sign_and_measured_volume_basis() {
    // Adrogué-Madias, Spasovski §7.1: (infusate Na + K - serum Na) / (TBW + 1).
    // H008: ±2/43 rounds to signed zero at one decimal place.
    for (sodium, potassium, change, meaning) in [
        (154, 0, 0.8, "rise of 0.8"),
        (77, 0, -1.0, "fall of 1.0"),
        (118, 0, -0.05, "fall of 0.05"),
        (118, 2, 0.0, "no change"),
        (118, 4, 0.05, "rise of 0.05"),
    ] {
        let r = run(
            "sodium_correction_rate",
            json!({"weight_kg":70,"total_body_water_fraction":0.6,
            "current_sodium_mmol_l":120,"infusate_sodium_mmol_l":sodium,"infusate_potassium_mmol_l":potassium}),
        );
        assert_eq!(r.working["estimated_total_body_water_l"], 42.0);
        assert_eq!(r.result, change);
        assert!(r.interpretation.contains(meaning), "{}", r.interpretation);
        assert!(r.result_heading(None).contains("mmol/L per litre"));
        assert!(r.interpretation.contains("osmotic demyelination"));
        assert!(!r.interpretation.contains("maximum of 8"));
    }
}

#[test]
fn adult_bmi_categories_start_at_the_published_lower_limits() {
    // WHO TRS 894: at 2 m, weight in kg is four times the BMI.
    let measures = |weight, height| json!({"weight_kg":weight,"height_cm":height});
    for (kg, category) in [
        (72, "underweight"),
        (74, "healthy weight"),
        (100, "overweight"),
        (120, "obesity class I"),
        (140, "obesity class II"),
        (160, "obesity class III"),
    ] {
        let r = run("bmi", measures(kg, 200));
        assert_eq!(r.result, f64::from(kg) / 4.0);
        assert_eq!(r.working["category"], category);
    }
    rejects("bmi", measures(19, 200));
    rejects("bmi", measures(75, 251));
}

#[test]
fn waist_ratios_match_their_boundary_notes() {
    let measures = |waist, height| json!({"waist_cm":waist,"height_cm":height});
    for (waist, ratio, category) in [
        (78, 0.39, "low central adiposity"),
        (80, 0.4, "acceptable / increased risk"),
        (100, 0.5, "elevated central adiposity"),
        (200, 1.0, "elevated central adiposity"),
    ] {
        let r = run("waist_to_height_ratio", measures(waist, 200));
        assert_eq!(r.result, ratio);
        assert_eq!(r.working["category"], category);
        assert_eq!(r.interpretation.contains("at or above"), waist >= 100);
    }
    rejects("waist_to_height_ratio", measures(29, 200));
    rejects("waist_to_height_ratio", measures(75, 251));
    let r = run(
        "waist_to_hip_ratio",
        json!({"adult":true,"sex":"male","waist_cm":80,"hip_cm":100}),
    );
    assert_eq!(r.working["ratio_display"], "0.800");
}
