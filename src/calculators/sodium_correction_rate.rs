// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Predicted change in serum sodium per litre of infusate in hyponatraemia
//! (the Adrogué-Madias formula).
//!
//! This is a static, single-litre prediction, not a fluid prescription or an
//! infusion-rate titration tool: actual response depends on ongoing losses,
//! intake, and physiological compensation, and must be followed with
//! frequent repeat sodium measurement.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::calculator::{CalcError, Calculator};
use crate::license::CalculatorLicense;
use crate::response::CalculationResponse;

pub const NAME: &str = "sodium_correction_rate";
pub const REFERENCE: &str = "Adrogué HJ, Madias NE. Hyponatremia. N Engl J Med. 2000;342(21):1581-1589. doi:10.1056/NEJM200005253422107. Spasovski G et al. Clinical practice guideline on diagnosis and treatment of hyponatraemia. Eur J Endocrinol. 2014;170(3):G1-G47, section 7. doi:10.1530/EJE-13-1020.";
pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Published clinical calculation method - independently implemented from the literature",
    "https://doi.org/10.1056/NEJM200005253422107",
);

const LIMITATIONS: &str = "This estimate for one litre cannot set an infusion rate, treatment target or safe correction limit. It excludes other intake and losses. Water diuresis can cause a faster rise than predicted. Rapid correction of chronic hyponatraemia risks osmotic demyelination. Assess symptoms, duration, risk factors and prior correction separately. Follow the local protocol for urgent assessment and repeat sodium measurements.";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SodiumCorrectionRateInput {
    pub weight_kg: f64,
    pub current_sodium_mmol_l: f64,
    pub infusate_sodium_mmol_l: f64,
    #[serde(default)]
    pub infusate_potassium_mmol_l: f64,
    pub total_body_water_fraction: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SodiumCorrectionRateOutcome {
    pub estimated_total_body_water_l: f64,
    pub predicted_change_per_litre_mmol_l: f64,
}

pub fn compute(
    input: &SodiumCorrectionRateInput,
) -> Result<SodiumCorrectionRateOutcome, CalcError> {
    for (name, value) in [
        ("weight_kg", input.weight_kg),
        ("current_sodium_mmol_l", input.current_sodium_mmol_l),
        ("infusate_sodium_mmol_l", input.infusate_sodium_mmol_l),
        ("infusate_potassium_mmol_l", input.infusate_potassium_mmol_l),
        ("total_body_water_fraction", input.total_body_water_fraction),
    ] {
        if !value.is_finite() {
            return Err(CalcError::InvalidInput(format!(
                "{name} must be a finite number"
            )));
        }
    }
    if input.weight_kg <= 0.0 {
        return Err(CalcError::InvalidInput("weight_kg must be positive".into()));
    }
    if !(100.0..135.0).contains(&input.current_sodium_mmol_l) {
        return Err(CalcError::InvalidInput(
            "current_sodium_mmol_l must be at least 100 and below 135".into(),
        ));
    }
    if !(0.0..=250.0).contains(&input.infusate_sodium_mmol_l) {
        return Err(CalcError::InvalidInput(
            "infusate_sodium_mmol_l must be between 0 and 250".into(),
        ));
    }
    if !(0.0..=80.0).contains(&input.infusate_potassium_mmol_l) {
        return Err(CalcError::InvalidInput(
            "infusate_potassium_mmol_l must be between 0 and 80".into(),
        ));
    }
    if !(0.3..=0.7).contains(&input.total_body_water_fraction) {
        return Err(CalcError::InvalidInput(
            "total_body_water_fraction must be between 0.3 and 0.7".into(),
        ));
    }

    let estimated_total_body_water_l = input.weight_kg * input.total_body_water_fraction;
    let predicted_change_per_litre_mmol_l = (input.infusate_sodium_mmol_l
        + input.infusate_potassium_mmol_l
        - input.current_sodium_mmol_l)
        / (estimated_total_body_water_l + 1.0);

    if !predicted_change_per_litre_mmol_l.is_finite() {
        return Err(CalcError::InvalidInput(
            "inputs produce a non-finite result".into(),
        ));
    }

    Ok(SodiumCorrectionRateOutcome {
        estimated_total_body_water_l,
        predicted_change_per_litre_mmol_l,
    })
}

pub fn build_response(input: &SodiumCorrectionRateInput) -> Result<CalculationResponse, CalcError> {
    let o = compute(input)?;
    let raw = o.predicted_change_per_litre_mmol_l;
    let change = super::within_band(raw, round1(raw), |v| (v < 0.0, v > 0.0));
    let water = o.estimated_total_body_water_l;
    let reported_water = super::within_band(water, round1(water), |v| v > 0.0);
    let mut working = Map::new();
    working.insert("estimated_total_body_water_l".into(), json!(reported_water));
    working.insert(
        "result_label".into(),
        json!("Predicted serum sodium change"),
    );
    working.insert("unit".into(), json!("mmol/L per litre infused"));

    let prediction = if change == 0.0 {
        "no change in serum sodium".to_string()
    } else {
        let direction = if change > 0.0 { "rise" } else { "fall" };
        let magnitude = if change.fract() == 0.0 {
            format!("{:.1}", change.abs())
        } else {
            change.abs().to_string()
        };
        format!("a serum sodium {direction} of {magnitude} mmol/L")
    };
    let interpretation = format!(
        "The formula predicts {prediction} per litre of infusate (sodium {} mmol/L, potassium {} mmol/L) with estimated total body water {reported_water} L. {LIMITATIONS}",
        input.infusate_sodium_mmol_l, input.infusate_potassium_mmol_l
    );

    Ok(CalculationResponse {
        calculator: NAME.to_string(),
        result: json!(change),
        interpretation,
        working,
        reference: REFERENCE.to_string(),
    })
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

pub struct SodiumCorrectionRate;
impl Calculator for SodiumCorrectionRate {
    fn name(&self) -> &'static str {
        NAME
    }
    fn title(&self) -> &'static str {
        "Predicted serum sodium change per litre (Adrogué-Madias)"
    }
    fn description(&self) -> &'static str {
        "Estimates serum sodium change after one litre of infusate in hyponatraemia. The estimate cannot determine an infusion rate or safe correction limit."
    }
    fn reference(&self) -> &'static str {
        REFERENCE
    }
    fn license(&self) -> CalculatorLicense {
        LICENSE
    }
    fn input_schema(&self) -> Value {
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema", "title": "SodiumCorrectionRateInput", "type": "object", "additionalProperties": false,
            "required": ["weight_kg", "current_sodium_mmol_l", "infusate_sodium_mmol_l", "total_body_water_fraction"],
            "properties": {
                "weight_kg": { "type": "number", "exclusiveMinimum": 0 },
                "current_sodium_mmol_l": { "type": "number", "minimum": 100, "exclusiveMaximum": 135, "description": "At least 100 and below 135 mmol/L" },
                "infusate_sodium_mmol_l": { "type": "number", "minimum": 0, "maximum": 250 },
                "infusate_potassium_mmol_l": { "type": "number", "minimum": 0, "maximum": 80, "default": 0, "description": "Omission means 0 mmol/L. Omit only for a confirmed potassium-free infusate." },
                "total_body_water_fraction": { "type": "number", "minimum": 0.3, "maximum": 0.7, "description": "Selected from clinical assessment (e.g. ~0.6 adult male, ~0.5 adult female, lower in older age), not inferred automatically" }
            }
        })
    }
    fn calculate(&self, input: &Value) -> Result<CalculationResponse, CalcError> {
        build_response(&super::parse_object(input)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_saline_raises_sodium() {
        // Adrogue-Madias worked example: 70kg male, Na 112, 0.6 TBW fraction, 0.9% saline (Na 154).
        // TBW = 42; delta = (154 - 112) / 43 = 0.977 mmol/L per litre.
        let out = compute(&SodiumCorrectionRateInput {
            weight_kg: 70.0,
            current_sodium_mmol_l: 112.0,
            infusate_sodium_mmol_l: 154.0,
            infusate_potassium_mmol_l: 0.0,
            total_body_water_fraction: 0.6,
        })
        .unwrap();
        assert!((out.estimated_total_body_water_l - 42.0).abs() < 1e-9);
        assert!((out.predicted_change_per_litre_mmol_l - 0.977).abs() < 0.001);
    }

    #[test]
    fn hypotonic_fluid_can_lower_sodium_further() {
        // 5% dextrose (Na 0, K 0) given to a hyponatraemic patient drops sodium further.
        let out = compute(&SodiumCorrectionRateInput {
            weight_kg: 70.0,
            current_sodium_mmol_l: 120.0,
            infusate_sodium_mmol_l: 0.0,
            infusate_potassium_mmol_l: 0.0,
            total_body_water_fraction: 0.6,
        })
        .unwrap();
        assert!(out.predicted_change_per_litre_mmol_l < 0.0);
    }

    #[test]
    fn potassium_contributes_like_sodium() {
        let with_k = compute(&SodiumCorrectionRateInput {
            weight_kg: 70.0,
            current_sodium_mmol_l: 120.0,
            infusate_sodium_mmol_l: 0.0,
            infusate_potassium_mmol_l: 40.0,
            total_body_water_fraction: 0.6,
        })
        .unwrap();
        let without_k = compute(&SodiumCorrectionRateInput {
            weight_kg: 70.0,
            current_sodium_mmol_l: 120.0,
            infusate_sodium_mmol_l: 0.0,
            infusate_potassium_mmol_l: 0.0,
            total_body_water_fraction: 0.6,
        })
        .unwrap();
        assert!(
            with_k.predicted_change_per_litre_mmol_l > without_k.predicted_change_per_litre_mmol_l
        );
    }

    #[test]
    fn rejects_sodium_outside_hyponatraemic_range() {
        assert!(
            compute(&SodiumCorrectionRateInput {
                weight_kg: 70.0,
                current_sodium_mmol_l: 140.0,
                infusate_sodium_mmol_l: 154.0,
                infusate_potassium_mmol_l: 0.0,
                total_body_water_fraction: 0.6,
            })
            .is_err()
        );
    }

    #[test]
    fn schema_and_engine_agree_on_upper_bound_and_potassium_default() {
        let schema = SodiumCorrectionRate.input_schema();
        let sodium = &schema["properties"]["current_sodium_mmol_l"];
        assert_eq!(sodium["exclusiveMaximum"], 135);
        assert!(sodium.get("maximum").is_none());
        let mut input = json!({
            "weight_kg": 70, "current_sodium_mmol_l": 134.9999,
            "infusate_sodium_mmol_l": 134, "total_body_water_fraction": 0.6
        });
        let r = SodiumCorrectionRate.calculate(&input).unwrap();
        assert_eq!(r.result, -0.02);
        assert!(r.interpretation.contains("potassium 0 mmol/L"));
        input["current_sodium_mmol_l"] = json!(135);
        assert!(SodiumCorrectionRate.calculate(&input).is_err());
    }

    #[test]
    fn dynamic_calculate_matches_typed() {
        let value = json!({
            "weight_kg": 70.0, "current_sodium_mmol_l": 112.0, "infusate_sodium_mmol_l": 154.0, "total_body_water_fraction": 0.6
        });
        let typed = SodiumCorrectionRateInput {
            weight_kg: 70.0,
            current_sodium_mmol_l: 112.0,
            infusate_sodium_mmol_l: 154.0,
            infusate_potassium_mmol_l: 0.0,
            total_body_water_fraction: 0.6,
        };
        let dynamic = SodiumCorrectionRate.calculate(&value).unwrap();
        assert_eq!(dynamic, build_response(&typed).unwrap());
    }

    #[test]
    fn rejects_missing_required_field() {
        assert!(
            SodiumCorrectionRate
                .calculate(&json!({"weight_kg": 70.0}))
                .is_err()
        );
    }
}
