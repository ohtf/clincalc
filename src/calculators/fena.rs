// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! FENa - Fractional Excretion of Sodium.
//!
//! Formula: FENa (%) = (U_Na × P_Cr) / (P_Na × U_Cr) × 100
//!
//! Because sodium appears in both numerator and denominator (same unit), and
//! creatinine likewise, the units cancel as long as each pair is consistent.
//! The recommended approach is to express both sodium values in mEq/L (or
//! mmol/L - numerically identical) and both creatinine values in the same
//! unit (mg/dL or µmol/L).
//!
//! The category names preserve historical reporting groups. Espinel (1976)
//! observed values below 1% and above 3% in selected oliguric patients.
//! That study does not validate a diagnostic threshold of 2%.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

pub use super::fractional_excretion::CreatinineUnit;
use super::fractional_excretion::{align_pair, at_cutoff, display_percent, unit_schema};
use crate::calculator::{CalcError, Calculator};
use crate::license::CalculatorLicense;
use crate::response::CalculationResponse;

pub const NAME: &str = "fena";

pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Public-domain method - implemented from the primary literature",
    "https://doi.org/10.1001/jama.1976.03270060029022",
);

pub const REFERENCE: &str = "Espinel CH. The FENa test. Use in the differential diagnosis of acute renal failure. \
JAMA. 1976;236(6):579-581. doi:10.1001/jama.1976.03270060029022. \
Limitations: Espinel and Gregory 1980, PMID 7363517; Pépin et al. 2007, PMID 17900456.";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FenaInput {
    /// Urine sodium (mEq/L or mmol/L)
    pub urine_sodium: f64,
    /// Plasma sodium (mEq/L or mmol/L - same unit as urine_sodium)
    pub plasma_sodium: f64,
    /// Urine creatinine. Supply both units if they differ.
    pub urine_creatinine: f64,
    /// Plasma creatinine. Supply both units if they differ.
    pub plasma_creatinine: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub urine_creatinine_unit: Option<CreatinineUnit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plasma_creatinine_unit: Option<CreatinineUnit>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FenaOutcome {
    pub fena_percent: f64,
    /// Historical reporting group. Do not infer a diagnosis from this field.
    pub category: &'static str,
    pub interpretation: String,
}

const LOW: f64 = 1.0;
const HIGH: f64 = 2.0;

fn band(percent: f64) -> (&'static str, &'static str) {
    if percent > 100.0 {
        (
            "check_inputs",
            "above 100%; check the units and that samples are paired",
        )
    } else if percent < LOW {
        (
            "pre_renal",
            "below 1%. This can occur in pre-renal states or acute glomerulonephritis",
        )
    } else if percent <= HIGH {
        ("indeterminate", "1-2% (indeterminate)")
    } else {
        ("intrinsic", "above 2% (historically labelled 'intrinsic')")
    }
}

pub fn compute(input: &FenaInput) -> Result<FenaOutcome, CalcError> {
    report(input).map(|(outcome, _)| outcome)
}

fn report(input: &FenaInput) -> Result<(FenaOutcome, String), CalcError> {
    if input.urine_sodium <= 0.0 || !input.urine_sodium.is_finite() {
        return Err(CalcError::InvalidInput(
            "urine_sodium must be positive".into(),
        ));
    }
    if input.plasma_sodium <= 0.0 || !input.plasma_sodium.is_finite() {
        return Err(CalcError::InvalidInput(
            "plasma_sodium must be positive".into(),
        ));
    }
    if input.urine_creatinine <= 0.0 || !input.urine_creatinine.is_finite() {
        return Err(CalcError::InvalidInput(
            "urine_creatinine must be positive".into(),
        ));
    }
    if input.plasma_creatinine <= 0.0 || !input.plasma_creatinine.is_finite() {
        return Err(CalcError::InvalidInput(
            "plasma_creatinine must be positive".into(),
        ));
    }

    let (urine_cr, plasma_cr) = align_pair(
        input.urine_creatinine,
        input.plasma_creatinine,
        input.urine_creatinine_unit.map(CreatinineUnit::factor),
        input.plasma_creatinine_unit.map(CreatinineUnit::factor),
        "creatinine",
    )?;
    let fena = (input.urine_sodium * plasma_cr) / (input.plasma_sodium * urine_cr) * 100.0;
    if !fena.is_finite() || fena == 0.0 {
        return Err(CalcError::InvalidInput(
            "FENa is outside the calculable range; check the measurements and units".into(),
        ));
    }

    let fena = at_cutoff(fena, LOW, HIGH);
    let (category, meaning) = band(fena);
    let display = display_percent(fena, 2, band);
    let interpretation = format!(
        "FENa {display}% - {meaning}. FENa alone cannot establish the cause of acute kidney injury. \
Recent diuretics can raise FENa."
    );

    let outcome = FenaOutcome {
        fena_percent: fena,
        category,
        interpretation,
    };
    Ok((outcome, display))
}

pub fn build_response(input: &FenaInput) -> Result<CalculationResponse, CalcError> {
    let (o, display) = report(input)?;
    let mut working = Map::new();
    working.insert("category".into(), json!(o.category));
    working.insert("result_unit".into(), json!("%"));
    working.insert("fena_percent".into(), json!(display));
    if input.urine_creatinine_unit.is_none() {
        working.insert(
            "unit_assumption".into(),
            json!("Matching urine and plasma creatinine units"),
        );
    }

    Ok(CalculationResponse {
        calculator: NAME.to_string(),
        result: json!(display),
        interpretation: o.interpretation,
        working,
        reference: REFERENCE.to_string(),
    })
}

pub struct Fena;

impl Calculator for Fena {
    fn name(&self) -> &'static str {
        NAME
    }

    fn title(&self) -> &'static str {
        "FENa (Fractional Excretion of Sodium)"
    }

    fn description(&self) -> &'static str {
        "Calculates fractional renal excretion of sodium from paired sodium and creatinine measurements. Diuretics can raise FENa."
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
            "title": "FenaInput",
            "type": "object",
            "additionalProperties": false,
            "required": ["urine_sodium", "plasma_sodium", "urine_creatinine", "plasma_creatinine"],
            "dependentRequired": {
                "urine_creatinine_unit": ["plasma_creatinine_unit"],
                "plasma_creatinine_unit": ["urine_creatinine_unit"]
            },
            "properties": {
                "urine_creatinine_unit": unit_schema(&CreatinineUnit::FACTORS, "Unit as reported for urine creatinine. Omit both creatinine units only for a matched-unit pair."),
                "plasma_creatinine_unit": unit_schema(&CreatinineUnit::FACTORS, "Unit as reported for plasma creatinine. Omit both creatinine units only for a matched-unit pair."),
                "urine_sodium": {
                    "type": "number",
                    "exclusiveMinimum": 0,
                    "description": "Urine sodium (mEq/L or mmol/L)"
                },
                "plasma_sodium": {
                    "type": "number",
                    "exclusiveMinimum": 0,
                    "description": "Plasma/serum sodium (same unit as urine_sodium)"
                },
                "urine_creatinine": {
                    "type": "number",
                    "exclusiveMinimum": 0,
                    "description": "Urine creatinine. Must match the plasma unit if no creatinine units are supplied."
                },
                "plasma_creatinine": {
                    "type": "number",
                    "exclusiveMinimum": 0,
                    "description": "Plasma/serum creatinine. Must match the urine unit if no creatinine units are supplied."
                }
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

    fn inp(u_na: f64, p_na: f64, u_cr: f64, p_cr: f64) -> FenaInput {
        FenaInput {
            urine_sodium: u_na,
            plasma_sodium: p_na,
            urine_creatinine: u_cr,
            plasma_creatinine: p_cr,
            urine_creatinine_unit: None,
            plasma_creatinine_unit: None,
        }
    }

    #[test]
    fn mixed_units_are_converted_and_anomalous_legacy_pair_is_not_classified() {
        let mut i = inp(40.0, 135.0, 5.0, 300.0);
        assert_eq!(compute(&i).unwrap().category, "check_inputs");
        i.urine_creatinine_unit = Some(CreatinineUnit::MmolL);
        assert!(compute(&i).is_err());
        i.plasma_creatinine_unit = Some(CreatinineUnit::UmolL);
        assert_eq!(
            compute(&i).unwrap(),
            compute(&inp(40.0, 135.0, 5000.0, 300.0)).unwrap()
        );
    }

    #[test]
    fn reported_fraction_and_category_agree_at_the_boundaries() {
        // With equal creatinines and plasma sodium 100, urine sodium
        // numerically equals FENa %. Check the engine's reporting policy.
        for (value, category) in [
            (0.99, "pre_renal"),
            (1.0, "indeterminate"),
            (2.0, "indeterminate"),
            (2.01, "intrinsic"),
            (100.0, "intrinsic"),
            (101.0, "check_inputs"),
        ] {
            let r = build_response(&inp(value, 100.0, 1.0, 1.0)).unwrap();
            assert_eq!(r.result, format!("{value:.2}"));
            assert_eq!(r.working["category"], category);
        }
        assert!(compute(&inp(f64::MAX, 140.0, 100.0, 2.0)).is_err());
        assert!(compute(&inp(10.0, 140.0, f64::MAX, 2.0)).is_err());
    }

    #[test]
    fn prerenal_low_fena() {
        // Classic pre-renal: low urine Na, high urine Cr concentration.
        // U_Na=20, P_Na=140, U_Cr=120, P_Cr=2.0 -> FENa = (20*2)/(140*120)*100 = 0.238%
        let o = compute(&inp(20.0, 140.0, 120.0, 2.0)).unwrap();
        assert!(
            (o.fena_percent - 0.238).abs() < 0.001,
            "got {}",
            o.fena_percent
        );
        assert!(o.interpretation.contains("pre-renal"));
    }

    #[test]
    fn intrinsic_high_fena() {
        // ATN: high urine Na, lower urine Cr concentration.
        // U_Na=80, P_Na=140, U_Cr=30, P_Cr=2.0 -> FENa = (80*2)/(140*30)*100 = 3.81%
        let o = compute(&inp(80.0, 140.0, 30.0, 2.0)).unwrap();
        assert!(
            (o.fena_percent - 3.810).abs() < 0.01,
            "got {}",
            o.fena_percent
        );
        assert!(o.interpretation.contains("intrinsic"));
    }

    #[test]
    fn indeterminate_range() {
        // FENa exactly 1.5%: U_Na=42, P_Na=140, U_Cr=40, P_Cr=2.0
        // (42*2)/(140*40)*100 = 84/5600*100 = 1.5%
        let o = compute(&inp(42.0, 140.0, 40.0, 2.0)).unwrap();
        assert!(
            (o.fena_percent - 1.5).abs() < 0.001,
            "got {}",
            o.fena_percent
        );
        assert!(o.interpretation.contains("indeterminate"));
    }

    #[test]
    fn rejects_zero_inputs() {
        assert!(compute(&inp(0.0, 140.0, 40.0, 2.0)).is_err());
        assert!(compute(&inp(20.0, 0.0, 40.0, 2.0)).is_err());
        assert!(compute(&inp(20.0, 140.0, 0.0, 2.0)).is_err());
        assert!(compute(&inp(20.0, 140.0, 40.0, 0.0)).is_err());
    }

    #[test]
    fn rejects_each_negative_concentration() {
        for (field, input) in [
            ("urine sodium", inp(-1.0, 140.0, 20.0, 2.0)),
            ("plasma sodium", inp(60.0, -1.0, 20.0, 2.0)),
            ("urine creatinine", inp(60.0, 140.0, -1.0, 2.0)),
            ("plasma creatinine", inp(60.0, 140.0, 20.0, -1.0)),
        ] {
            let result = build_response(&input);
            assert!(
                matches!(result, Err(CalcError::InvalidInput(_))),
                "{field}: {result:?}"
            );
        }
    }

    #[test]
    fn dynamic_calculate_matches_typed() {
        let value = json!({
            "urine_sodium": 20.0,
            "plasma_sodium": 140.0,
            "urine_creatinine": 120.0,
            "plasma_creatinine": 2.0
        });
        let dynamic = Fena.calculate(&value).unwrap();
        let typed = build_response(&inp(20.0, 140.0, 120.0, 2.0)).unwrap();
        assert_eq!(dynamic, typed);
    }
}
