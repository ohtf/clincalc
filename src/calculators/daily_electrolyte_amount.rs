// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! CALC-130: Absolute daily amount from an already prescribed mmol/kg/day.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::neonatal::{parse_object, positive, response};
use crate::{CalcError, CalculationResponse, Calculator, CalculatorLicense};

pub const NAME: &str = "daily_electrolyte_amount";
pub const REFERENCE: &str = "NICE NG154, Neonatal parenteral nutrition, section 1.5 (expresses nutrient input in mmol/kg/day). This calculation independently cancels kg and applies no guideline ranges.";
pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Independent implementation of factual unit arithmetic; no guideline text or tables reproduced",
    "https://www.nice.org.uk/guidance/ng154/chapter/Recommendations#constituents-of-neonatal-parenteral-nutrition",
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Electrolyte {
    Sodium,
    Potassium,
    Chloride,
    Calcium,
    Magnesium,
    Phosphate,
}

impl Electrolyte {
    fn label(self) -> &'static str {
        match self {
            Self::Sodium => "sodium",
            Self::Potassium => "potassium",
            Self::Chloride => "chloride",
            Self::Calcium => "calcium",
            Self::Magnesium => "magnesium",
            Self::Phosphate => "phosphate",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DailyElectrolyteAmountInput {
    pub electrolyte: Electrolyte,
    pub weight_kg: f64,
    pub prescribed_mmol_per_kg_per_day: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DailyElectrolyteAmountOutcome {
    pub electrolyte: Electrolyte,
    pub total_mmol_per_day: f64,
}

pub fn compute(
    input: &DailyElectrolyteAmountInput,
) -> Result<DailyElectrolyteAmountOutcome, CalcError> {
    positive("weight_kg", input.weight_kg)?;
    positive(
        "prescribed_mmol_per_kg_per_day",
        input.prescribed_mmol_per_kg_per_day,
    )?;
    let total_mmol_per_day = input.weight_kg * input.prescribed_mmol_per_kg_per_day;
    positive("computed daily amount", total_mmol_per_day)?;
    Ok(DailyElectrolyteAmountOutcome {
        electrolyte: input.electrolyte,
        total_mmol_per_day,
    })
}

pub fn build_response(
    input: &DailyElectrolyteAmountInput,
) -> Result<CalculationResponse, CalcError> {
    let outcome = compute(input)?;
    Ok(response(
        NAME,
        outcome.total_mmol_per_day,
        "mmol/day",
        &format!(
            "Total {} from the entered prescription. This does not recommend or check a prescription, convert between mmol and mEq, or determine preparation volume.",
            outcome.electrolyte.label()
        ),
        REFERENCE,
        [
            ("electrolyte", json!(outcome.electrolyte)),
            ("weight_kg", json!(input.weight_kg)),
            (
                "prescribed_mmol_per_kg_per_day",
                json!(input.prescribed_mmol_per_kg_per_day),
            ),
        ],
    ))
}

pub struct DailyElectrolyteAmount;

impl Calculator for DailyElectrolyteAmount {
    fn name(&self) -> &'static str {
        NAME
    }
    fn title(&self) -> &'static str {
        "Prescribed Daily Electrolyte Amount"
    }
    fn description(&self) -> &'static str {
        "Converts an existing electrolyte prescription in mmol/kg/day to mmol/day, without recommending an amount."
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
            "title": "DailyElectrolyteAmountInput", "type": "object", "additionalProperties": false,
            "required": ["electrolyte", "weight_kg", "prescribed_mmol_per_kg_per_day"],
            "properties": {
                "electrolyte": {"type": "string", "enum": ["sodium", "potassium", "chloride", "calcium", "magnesium", "phosphate"], "description": "Labels the existing prescription; does not change the arithmetic."},
                "weight_kg": {"type": "number", "exclusiveMinimum": 0, "description": "Weight in kg, not grams."},
                "prescribed_mmol_per_kg_per_day": {"type": "number", "exclusiveMinimum": 0, "description": "Already prescribed mmol/kg/day, not mEq/kg/day, mg/kg/day or a stock concentration."}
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
    fn cancels_kg_and_preserves_the_named_electrolyte() {
        // Synthetic dimensional vector, not a clinical prescription:
        // 0.75 kg × 1.5 mmol/kg/day = 1.125 mmol/day.
        let result = DailyElectrolyteAmount.calculate(&json!({"electrolyte": "calcium", "weight_kg": 0.75, "prescribed_mmol_per_kg_per_day": 1.5})).unwrap();
        assert_eq!(result.result, json!(1.125));
        assert_eq!(result.working["electrolyte"], json!("calcium"));
        assert_eq!(result.working["result_unit"], json!("mmol/day"));
    }

    #[test]
    fn rejects_wrong_units_missing_label_and_numeric_extremes() {
        for value in [
            json!({"electrolyte": "calcium", "weight_kg": 1, "prescribed_meq_per_kg_per_day": 1}),
            json!({"weight_kg": 1, "prescribed_mmol_per_kg_per_day": 1}),
            json!({"electrolyte": "sodium", "weight_kg": 1, "prescribed_mmol_per_kg_per_day": 0}),
        ] {
            assert!(DailyElectrolyteAmount.calculate(&value).is_err(), "{value}");
        }
        for (weight, amount) in [(f64::MAX, 2.0), (0.25, f64::from_bits(1)), (f64::NAN, 1.0)] {
            assert!(
                compute(&DailyElectrolyteAmountInput {
                    electrolyte: Electrolyte::Sodium,
                    weight_kg: weight,
                    prescribed_mmol_per_kg_per_day: amount
                })
                .is_err()
            );
        }
    }
}
