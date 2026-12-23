// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::{fs, path::Path};

use clincalc::{CalcError, calculators::*};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

/// H004/C010: a `required` key can still be an Option in Rust. Remove
/// each key from a working request so another error cannot mask a default.
#[test]
fn examples_reject_omitted_required_fields() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    for entry in fs::read_dir(examples).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let name = path
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .replace('-', "_");
        let calc = clincalc::get(&name).unwrap_or_else(|| panic!("unknown calculator: {name}"));
        let input: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        calc.calculate(&input)
            .unwrap_or_else(|err| panic!("{name}: invalid example: {err}"));
        let schema = calc.input_schema();
        if let Some(required) = schema["required"].as_array() {
            for field in required {
                let key = field.as_str().unwrap();
                let mut incomplete = input.clone();
                assert!(incomplete.as_object_mut().unwrap().remove(key).is_some());
                assert!(
                    matches!(calc.calculate(&incomplete), Err(CalcError::InvalidInput(_))),
                    "{name}: accepted missing {key}"
                );
            }
        }
    }
}

/// Optional non-nullable fields must survive a round trip through the
/// typed API as omissions. In particular APACHE II uses one of two gases.
#[test]
fn serialising_typed_inputs_does_not_invent_null_observations() {
    fn check<T: DeserializeOwned + Serialize>(name: &str, request: Value) {
        let calc = clincalc::get(name).unwrap();
        let expected = calc.calculate(&request).unwrap();
        let typed: T = serde_json::from_value(request).unwrap();
        let encoded = serde_json::to_value(typed).unwrap();
        assert_eq!(calc.calculate(&encoded), Ok(expected), "{name}: {encoded}");
    }

    check::<aa_gradient::AaGradientInput>(
        "aa_gradient",
        json!({
            "fio2": 0.21, "pao2_mm_hg": 90, "paco2_mm_hg": 40
        }),
    );
    check::<alcohol_units::AlcoholUnitsInput>(
        "alcohol_units",
        json!({
            "volume_ml": 250, "abv_percent": 4
        }),
    );
    check::<anion_gap::AnionGapInput>(
        "anion_gap",
        json!({
            "sodium_mmol_l": 140, "chloride_mmol_l": 105, "bicarbonate_mmol_l": 24
        }),
    );
    let mut apache = json!({
        "temperature_c": 37, "mean_arterial_pressure_mm_hg": 85, "heart_rate": 85,
        "respiratory_rate": 16, "fio2": 0.21, "pao2_mm_hg": 90, "arterial_ph": 7.4,
        "sodium_mmol_l": 140, "potassium_mmol_l": 4, "creatinine_mg_dl": 1,
        "hematocrit_percent": 40, "wbc_10_9_l": 8, "glasgow_coma_scale": 15,
        "age": 35, "chronic_health_status": "none"
    });
    check::<apache2::Apache2Input>("apache2", apache.clone());
    apache.as_object_mut().unwrap().remove("pao2_mm_hg");
    apache["fio2"] = json!(0.5);
    apache["aa_gradient_mm_hg"] = json!(120);
    check::<apache2::Apache2Input>("apache2", apache);
    check::<canadian_cspine::CanadianCspineInput>(
        "canadian_cspine",
        json!({
            "age_65_or_over": true, "dangerous_mechanism": false,
            "paresthesias_in_extremities": false, "simple_rear_end_mvc": false,
            "sitting_position_in_ed": false, "ambulatory_at_any_time_since_injury": false,
            "delayed_onset_of_neck_pain": false, "absence_of_midline_cspine_tenderness": false
        }),
    );
    check::<gestational_age::GestationalAgeInput>(
        "gestational_age",
        json!({
            "last_menstrual_period": {"year": 2026, "month": 1, "day": 2},
            "reference_date": {"year": 2026, "month": 2, "day": 1}
        }),
    );
    check::<ideal_body_weight::IdealBodyWeightInput>(
        "ideal_body_weight",
        json!({
            "sex": "Male", "height_cm": 175
        }),
    );
    check::<qtc::QtcInput>("qtc", json!({"qt_ms": 400, "heart_rate_bpm": 65}));
    check::<serum_osmolality::SerumOsmolalityInput>(
        "serum_osmolality",
        json!({
            "sodium_mmol_l": 140, "glucose_mmol_l": 5, "urea_mmol_l": 5
        }),
    );
}
