// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! CALC-128: Convert an existing weight-based prescription to a daily volume
//! and a uniform hourly rate over 24 hours. For evaluation, not clinical use.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{CalcError, CalculationResponse, Calculator, CalculatorLicense};

pub const NAME: &str = "daily_fluid_volume";
pub const REFERENCE: &str = "NIST Special Publication 811, section 5.1.1, table 6 (the day is 24 hours). Independent dimensional conversion; no prescribed ranges are supplied.";
pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Independent implementation of factual unit arithmetic; no source text or tables reproduced",
    "https://www.nist.gov/pml/special-publication-811/nist-guide-si-chapter-5-units-outside-si#table6",
);

const HOURS_PER_DAY: f64 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DailyFluidVolumeInput {
    pub weight_kg: f64,
    pub prescribed_ml_per_kg_per_day: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DailyFluidVolumeOutcome {
    pub total_ml_per_day: f64,
    pub continuous_ml_per_hour: f64,
}

pub fn compute(input: &DailyFluidVolumeInput) -> Result<DailyFluidVolumeOutcome, CalcError> {
    for (name, value) in [
        ("weight_kg", input.weight_kg),
        (
            "prescribed_ml_per_kg_per_day",
            input.prescribed_ml_per_kg_per_day,
        ),
    ] {
        if !value.is_finite() || value <= 0.0 {
            return Err(CalcError::InvalidInput(format!(
                "{name} must be finite and greater than zero"
            )));
        }
    }

    let total_ml_per_day = input.prescribed_ml_per_kg_per_day * input.weight_kg;
    let continuous_ml_per_hour = total_ml_per_day / HOURS_PER_DAY;
    if !total_ml_per_day.is_finite() || continuous_ml_per_hour == 0.0 {
        return Err(CalcError::InvalidInput(
            "daily volume or hourly rate is outside the representable range".into(),
        ));
    }

    Ok(DailyFluidVolumeOutcome {
        total_ml_per_day,
        continuous_ml_per_hour,
    })
}

pub fn build_response(input: &DailyFluidVolumeInput) -> Result<CalculationResponse, CalcError> {
    let outcome = compute(input)?;
    Ok(CalculationResponse {
        calculator: NAME.into(),
        result: json!(outcome.total_ml_per_day),
        interpretation: format!(
            "{} mL/day from the entered prescription; {} mL/h if delivered uniformly over 24 hours. This does not select or check a prescription or cover interrupted or split delivery. For evaluation only, not for clinical use.",
            outcome.total_ml_per_day, outcome.continuous_ml_per_hour,
        ),
        working: [
            ("weight_kg".into(), json!(input.weight_kg)),
            (
                "prescribed_ml_per_kg_per_day".into(),
                json!(input.prescribed_ml_per_kg_per_day),
            ),
            ("result_unit".into(), json!("mL/day")),
            ("duration_hours".into(), json!(HOURS_PER_DAY)),
            (
                "continuous_ml_per_hour".into(),
                json!(outcome.continuous_ml_per_hour),
            ),
        ]
        .into_iter()
        .collect(),
        reference: REFERENCE.into(),
    })
}

pub struct DailyFluidVolume;

impl Calculator for DailyFluidVolume {
    fn name(&self) -> &'static str {
        NAME
    }

    fn title(&self) -> &'static str {
        "Prescribed Daily Fluid Volume"
    }

    fn description(&self) -> &'static str {
        "Converts an existing weight-based fluid prescription to a daily total and continuous 24-hour rate."
    }

    fn reference(&self) -> &'static str {
        REFERENCE
    }

    fn license(&self) -> CalculatorLicense {
        LICENSE
    }

    fn input_schema(&self) -> Value {
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "title": "DailyFluidVolumeInput",
            "type": "object",
            "additionalProperties": false,
            "required": ["weight_kg", "prescribed_ml_per_kg_per_day"],
            "properties": {
                "weight_kg": { "type": "number", "exclusiveMinimum": 0, "description": "Weight in kilograms (not grams)." },
                "prescribed_ml_per_kg_per_day": { "type": "number", "exclusiveMinimum": 0, "description": "Already prescribed fluid volume in mL/kg/day, for uniform delivery over 24 hours." }
            }
        })
    }

    fn calculate(&self, input: &Value) -> Result<CalculationResponse, CalcError> {
        if !input.is_object() {
            return Err(CalcError::InvalidInput(
                "expected an object with named, unit-specific inputs".into(),
            ));
        }
        let parsed: DailyFluidVolumeInput = serde_json::from_value(input.clone())
            .map_err(|error| CalcError::InvalidInput(error.to_string()))?;
        build_response(&parsed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_by_dimensional_analysis() {
        // Synthetic vector derived from cancellation of kg and NIST SP 811
        // table 6: 1.5 kg × 68 mL/kg/day = 102 mL/day = 4.25 mL/h.
        let outcome = compute(&DailyFluidVolumeInput {
            weight_kg: 1.5,
            prescribed_ml_per_kg_per_day: 68.0,
        })
        .unwrap();
        assert_eq!(outcome.total_ml_per_day, 102.0);
        assert_eq!(outcome.continuous_ml_per_hour, 4.25);
    }

    #[test]
    fn matches_pinned_neomate_regression_vector() {
        let response = crate::get(NAME)
            .expect("daily fluid volume is registered")
            .calculate(&json!({"weight_kg": 3, "prescribed_ml_per_kg_per_day": 100}))
            .unwrap();
        assert_eq!(response.result, json!(300.0));
        assert_eq!(response.working["result_unit"], json!("mL/day"));
        assert_eq!(response.working["continuous_ml_per_hour"], json!(12.5));
        assert_eq!(response.working["duration_hours"], json!(24.0));
        assert!(response.interpretation.contains("not for clinical use"));
    }

    #[test]
    fn does_not_round_a_sub_kilogram_input_or_its_outputs() {
        let outcome = compute(&DailyFluidVolumeInput {
            weight_kg: 0.625,
            prescribed_ml_per_kg_per_day: 75.0,
        })
        .unwrap();
        assert_eq!(outcome.total_ml_per_day, 46.875);
        assert_eq!(outcome.continuous_ml_per_hour, 1.953125);
    }

    #[test]
    fn rejects_invalid_inputs_and_unrepresentable_outputs() {
        for (weight, prescription) in [
            (0.0, 1.0),
            (-1.0, 1.0),
            (f64::NAN, 1.0),
            (f64::INFINITY, 1.0),
            (1.0, 0.0),
            (1.0, -1.0),
            (1.0, f64::NAN),
            (1.0, f64::INFINITY),
            (2.0, f64::MAX),
            (1.0, f64::from_bits(1)),
            (0.25, f64::from_bits(1)),
        ] {
            assert!(
                compute(&DailyFluidVolumeInput {
                    weight_kg: weight,
                    prescribed_ml_per_kg_per_day: prescription,
                })
                .is_err(),
                "accepted {weight} kg and {prescription} mL/kg/day"
            );
        }
    }

    #[test]
    fn rejects_missing_or_unrecognised_units() {
        for input in [
            json!([1.5, 100]),
            json!({"weight_g": 1500, "prescribed_ml_per_kg_per_day": 100}),
            json!({"weight_kg": 1.5, "prescribed_ml_per_kg_per_day": 100, "hours": 12}),
            json!({"weight_kg": 1.5}),
        ] {
            assert!(DailyFluidVolume.calculate(&input).is_err(), "{input}");
        }
    }
}
