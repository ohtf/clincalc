// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! CALC-129: Glucose delivery by one specified IV infusion. No treatment targets.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::neonatal::{parse_object, positive, response, within};
use crate::{CalcError, CalculationResponse, Calculator, CalculatorLicense};

pub const NAME: &str = "glucose_infusion_rate";
pub const REFERENCE: &str = "BAPM. Identification and Management of Neonatal Hypoglycaemia in the Full-Term Infant (Birth to 72 hours), January 2024, Appendix 4 (equation corrected September 2024). Arithmetic only; no treatment guidance is applied.";
pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Independent implementation of factual unit arithmetic; no guideline text or tables reproduced",
    "https://www.bapm.org/resources/identification-and-management-of-neonatal-hypoglycaemia-in-the-full-term-infant-birth-72-hours",
);

// NeoMate parity limits: supported inputs, not prescribing limits.
const MAX_GLUCOSE_PERCENT_WV: f64 = 50.0;
const MAX_RATE_ML_PER_HOUR: f64 = 1000.0;
const MG_PER_ML_PER_PERCENT_WV: f64 = 1000.0 / 100.0;
const MINUTES_PER_HOUR: f64 = 60.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlucoseInfusionRateInput {
    pub glucose_percent_wv: f64,
    pub rate_ml_per_hour: f64,
    pub weight_kg: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlucoseInfusionRateOutcome {
    pub glucose_mg_per_ml: f64,
    pub rate_mg_per_kg_per_min: f64,
}

pub fn compute(input: &GlucoseInfusionRateInput) -> Result<GlucoseInfusionRateOutcome, CalcError> {
    positive("weight_kg", input.weight_kg)?;
    positive("glucose_percent_wv", input.glucose_percent_wv)?;
    positive("rate_ml_per_hour", input.rate_ml_per_hour)?;
    within(
        "glucose_percent_wv",
        input.glucose_percent_wv,
        0.0,
        MAX_GLUCOSE_PERCENT_WV,
    )?;
    within(
        "rate_ml_per_hour",
        input.rate_ml_per_hour,
        0.0,
        MAX_RATE_ML_PER_HOUR,
    )?;

    let glucose_mg_per_ml = input.glucose_percent_wv * MG_PER_ML_PER_PERCENT_WV;
    let rate_mg_per_kg_per_min =
        glucose_mg_per_ml * input.rate_ml_per_hour / MINUTES_PER_HOUR / input.weight_kg;
    positive("computed glucose infusion rate", rate_mg_per_kg_per_min)?;
    Ok(GlucoseInfusionRateOutcome {
        glucose_mg_per_ml,
        rate_mg_per_kg_per_min,
    })
}

pub fn build_response(input: &GlucoseInfusionRateInput) -> Result<CalculationResponse, CalcError> {
    let outcome = compute(input)?;
    Ok(response(
        NAME,
        outcome.rate_mg_per_kg_per_min,
        "mg/kg/min",
        "Glucose delivery from the specified infusion only. This does not sum other sources, recommend a rate or assess whether delivery is appropriate.",
        REFERENCE,
        [
            ("glucose_percent_wv", json!(input.glucose_percent_wv)),
            ("glucose_mg_per_ml", json!(outcome.glucose_mg_per_ml)),
            ("rate_ml_per_hour", json!(input.rate_ml_per_hour)),
            ("weight_kg", json!(input.weight_kg)),
        ],
    ))
}

pub struct GlucoseInfusionRate;

impl Calculator for GlucoseInfusionRate {
    fn name(&self) -> &'static str {
        NAME
    }
    fn title(&self) -> &'static str {
        "Glucose Infusion Rate"
    }
    fn description(&self) -> &'static str {
        "Calculates glucose delivery in mg/kg/min from one specified infusion; does not select a target or rate."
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
            "title": "GlucoseInfusionRateInput", "type": "object", "additionalProperties": false,
            "required": ["glucose_percent_wv", "rate_ml_per_hour", "weight_kg"],
            "properties": {
                "glucose_percent_wv": {"type": "number", "exclusiveMinimum": 0, "maximum": MAX_GLUCOSE_PERCENT_WV, "description": "Glucose concentration in g per 100 mL (% w/v); enter 10 for 10%, not 0.10."},
                "rate_ml_per_hour": {"type": "number", "exclusiveMinimum": 0, "maximum": MAX_RATE_ML_PER_HOUR, "description": "Absolute flow in mL/h, not mL/kg/day."},
                "weight_kg": {"type": "number", "exclusiveMinimum": 0, "description": "Weight in kg, not grams."}
            }
        })
    }
    fn calculate(&self, input: &Value) -> Result<CalculationResponse, CalcError> {
        build_response(&parse_object(input)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bapm_appendix_four_equation() {
        // Synthetic input: 15 mL/h in 3 kg = 120 mL/kg/day.
        // BAPM's September 2024 equation gives 120 × 10 / 144 mg/kg/min.
        let outcome = compute(&GlucoseInfusionRateInput {
            glucose_percent_wv: 10.0,
            rate_ml_per_hour: 15.0,
            weight_kg: 3.0,
        })
        .unwrap();
        assert_eq!(outcome.glucose_mg_per_ml, 100.0);
        assert!((outcome.rate_mg_per_kg_per_min - 25.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn fractional_stock_and_weight_match_units() {
        // 12.5 g/100 mL at 3 mL/h = 375 mg/h; 1.25 kg gives 5 mg/kg/min.
        let result = GlucoseInfusionRate
            .calculate(
                &json!({"glucose_percent_wv": 12.5, "rate_ml_per_hour": 3, "weight_kg": 1.25}),
            )
            .unwrap();
        assert_eq!(result.result, json!(5.0));
        assert_eq!(result.working["result_unit"], json!("mg/kg/min"));
    }

    #[test]
    fn rejects_invalid_inputs_and_does_not_silently_convert_flow() {
        for input in [
            json!({"glucose_percent_wv": 10, "rate_ml_per_hour": 0, "weight_kg": 3}),
            json!({"glucose_percent_wv": 51, "rate_ml_per_hour": 5, "weight_kg": 3}),
            json!({"glucose_percent_wv": 10, "rate_ml_per_hour": 1001, "weight_kg": 3}),
            json!({"glucose_percent_wv": 10, "rate_ml_per_hour": 5, "weight_kg": 0}),
            json!({"glucose_percent_wv": 10, "rate_ml_per_kg_per_day": 120, "weight_kg": 3}),
        ] {
            assert!(GlucoseInfusionRate.calculate(&input).is_err(), "{input}");
        }
        assert!(
            compute(&GlucoseInfusionRateInput {
                glucose_percent_wv: f64::NAN,
                rate_ml_per_hour: 15.0,
                weight_kg: 3.0
            })
            .is_err()
        );
    }
}
