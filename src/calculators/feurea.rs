// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! FEUrea - Fractional Excretion of Urea.
//!
//! Formula: FEUrea (%) = (U_urea x P_Cr) / (P_urea x U_Cr) x 100
//!
//! The category names preserve historical reporting groups. The findings of
//! Carvounis (2002) on diuretics did not generalise to every cohort. Pépin
//! (2007) found poor specificity for transient AKI after diuretics. Cox
//! (2020) observed changes across 35% after intravenous loop diuretics.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

pub use super::fractional_excretion::{CreatinineUnit, UreaUnit};
use super::fractional_excretion::{align_pair, at_cutoff, display_percent, unit_schema};
use crate::calculator::{CalcError, Calculator};
use crate::license::CalculatorLicense;
use crate::response::CalculationResponse;

pub const NAME: &str = "feurea";

pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Public-domain method - implemented from the primary literature",
    "https://doi.org/10.1046/j.1523-1755.2002.00683.x",
);

pub const REFERENCE: &str = "Carvounis CP, Nisar S, Guro-Razuman S. Significance of the fractional excretion of urea in the differential diagnosis of acute renal failure. Kidney Int. 2002;62(6):2223-2229. doi:10.1046/j.1523-1755.2002.00683.x. Limitations: Pépin et al. 2007, PMID 17900456; Cox et al. 2020, PMID 32007554.";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeureaInput {
    /// Urine urea or urea nitrogen. Supply both units if they differ.
    pub urine_urea: f64,
    /// Plasma urea or urea nitrogen. Supply both units if they differ.
    pub plasma_urea: f64,
    /// Urine creatinine. Supply both units if they differ.
    pub urine_creatinine: f64,
    /// Plasma creatinine. Supply both units if they differ.
    pub plasma_creatinine: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub urine_creatinine_unit: Option<CreatinineUnit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plasma_creatinine_unit: Option<CreatinineUnit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub urine_urea_unit: Option<UreaUnit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plasma_urea_unit: Option<UreaUnit>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FeureaOutcome {
    pub feurea_percent: f64,
    /// Historical reporting group. Do not infer a diagnosis from this field.
    pub category: &'static str,
    pub interpretation: String,
}

const LOW: f64 = 35.0;
const HIGH: f64 = 50.0;

fn band(percent: f64) -> (&'static str, &'static str) {
    if percent > 100.0 {
        (
            "check_inputs",
            "above 100%; check the units and that samples are paired",
        )
    } else if percent < LOW {
        ("pre_renal", "below 35%. This can occur in pre-renal states")
    } else if percent < HIGH {
        ("indeterminate", "35% to below 50% (indeterminate)")
    } else {
        (
            "intrinsic",
            "at least 50% (historically labelled 'intrinsic')",
        )
    }
}

pub fn compute(input: &FeureaInput) -> Result<FeureaOutcome, CalcError> {
    report(input).map(|(outcome, _)| outcome)
}

fn report(input: &FeureaInput) -> Result<(FeureaOutcome, String), CalcError> {
    for (name, value) in [
        ("urine_urea", input.urine_urea),
        ("plasma_urea", input.plasma_urea),
        ("urine_creatinine", input.urine_creatinine),
        ("plasma_creatinine", input.plasma_creatinine),
    ] {
        if value <= 0.0 || !value.is_finite() {
            return Err(CalcError::InvalidInput(format!(
                "{name} must be a finite positive number"
            )));
        }
    }

    let (urine_cr, plasma_cr) = align_pair(
        input.urine_creatinine,
        input.plasma_creatinine,
        input.urine_creatinine_unit.map(CreatinineUnit::factor),
        input.plasma_creatinine_unit.map(CreatinineUnit::factor),
        "creatinine",
    )?;
    let (urine_urea, plasma_urea) = align_pair(
        input.urine_urea,
        input.plasma_urea,
        input.urine_urea_unit.map(UreaUnit::factor),
        input.plasma_urea_unit.map(UreaUnit::factor),
        "urea",
    )?;
    let feurea = (urine_urea * plasma_cr) / (plasma_urea * urine_cr) * 100.0;
    if !feurea.is_finite() || feurea == 0.0 {
        return Err(CalcError::InvalidInput(
            "FEUrea is outside the calculable range; check the measurements and units".into(),
        ));
    }

    let feurea = at_cutoff(feurea, LOW, HIGH);
    let (category, meaning) = band(feurea);
    let display = display_percent(feurea, 1, band);
    let interpretation = format!(
        "FEUrea {display}% - {meaning}. FEUrea alone cannot establish the cause of acute kidney injury. \
Loop diuretics can shift FEUrea across 35%."
    );

    let outcome = FeureaOutcome {
        feurea_percent: feurea,
        category,
        interpretation,
    };
    Ok((outcome, display))
}

pub fn build_response(input: &FeureaInput) -> Result<CalculationResponse, CalcError> {
    let (o, display) = report(input)?;
    let mut working = Map::new();
    working.insert("category".into(), json!(o.category));
    working.insert("result_unit".into(), json!("%"));
    working.insert("feurea_percent".into(), json!(display));
    let assumed = match (input.urine_creatinine_unit, input.urine_urea_unit) {
        (None, None) => Some(
            "Matching creatinine units and matching urea units (both urea or both urea nitrogen)",
        ),
        (None, _) => Some("Matching urine and plasma creatinine units"),
        (_, None) => Some("Matching urea units (both urea or both urea nitrogen)"),
        _ => None,
    };
    if let Some(assumption) = assumed {
        working.insert("unit_assumption".into(), json!(assumption));
    }

    Ok(CalculationResponse {
        calculator: NAME.to_string(),
        result: json!(display),
        interpretation: o.interpretation,
        working,
        reference: REFERENCE.to_string(),
    })
}

pub struct Feurea;

impl Calculator for Feurea {
    fn name(&self) -> &'static str {
        NAME
    }
    fn title(&self) -> &'static str {
        "FEUrea (Fractional Excretion of Urea)"
    }
    fn description(&self) -> &'static str {
        "Calculates fractional renal excretion of urea from paired urea and creatinine measurements. Loop diuretics can change FEUrea."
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
            "title": "FeureaInput",
            "type": "object",
            "additionalProperties": false,
            "required": ["urine_urea", "plasma_urea", "urine_creatinine", "plasma_creatinine"],
            "dependentRequired": {
                "urine_creatinine_unit": ["plasma_creatinine_unit"],
                "plasma_creatinine_unit": ["urine_creatinine_unit"],
                "urine_urea_unit": ["plasma_urea_unit"],
                "plasma_urea_unit": ["urine_urea_unit"]
            },
            "properties": {
                "urine_creatinine_unit": unit_schema(&CreatinineUnit::FACTORS, "Unit as reported for urine creatinine. Omit both creatinine units only for a matched-unit pair."),
                "plasma_creatinine_unit": unit_schema(&CreatinineUnit::FACTORS, "Unit as reported for plasma creatinine. Omit both creatinine units only for a matched-unit pair."),
                "urine_urea_unit": unit_schema(&UreaUnit::FACTORS, "Unit as reported for urine urea or urine urea nitrogen. Omit both urea units only for a matched-unit pair."),
                "plasma_urea_unit": unit_schema(&UreaUnit::FACTORS, "Unit as reported for plasma urea or blood urea nitrogen. Omit both urea units only for a matched-unit pair."),
                "urine_urea": { "type": "number", "exclusiveMinimum": 0, "description": "Urine urea or urea nitrogen. Supply both urea units if they differ." },
                "plasma_urea": { "type": "number", "exclusiveMinimum": 0, "description": "Plasma urea or urea nitrogen. Supply both urea units if they differ." },
                "urine_creatinine": { "type": "number", "exclusiveMinimum": 0, "description": "Urine creatinine. Supply both creatinine units if they differ." },
                "plasma_creatinine": { "type": "number", "exclusiveMinimum": 0, "description": "Plasma creatinine. Supply both creatinine units if they differ." }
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

    fn inp(u_urea: f64, p_urea: f64, u_cr: f64, p_cr: f64) -> FeureaInput {
        FeureaInput {
            urine_urea: u_urea,
            plasma_urea: p_urea,
            urine_creatinine: u_cr,
            plasma_creatinine: p_cr,
            urine_creatinine_unit: None,
            plasma_creatinine_unit: None,
            urine_urea_unit: None,
            plasma_urea_unit: None,
        }
    }

    #[test]
    fn converts_creatinine_and_urea_nitrogen_independently() {
        let mut i = inp(100.0, 28.0, 10.0, 250.0);
        assert_eq!(compute(&i).unwrap().category, "check_inputs");
        i.urine_creatinine_unit = Some(CreatinineUnit::MmolL);
        i.plasma_creatinine_unit = Some(CreatinineUnit::UmolL);
        i.urine_urea_unit = Some(UreaUnit::MmolL);
        assert!(compute(&i).is_err());
        i.plasma_urea_unit = Some(UreaUnit::UreaNitrogenMgDl);
        assert!((compute(&i).unwrap().feurea_percent - 25.0).abs() < 1e-9);
    }

    #[test]
    fn converts_urea_mass_separately_from_urea_nitrogen() {
        // 10 mmol/L = 60.06 mg/dL of urea or 28 mg/dL of urea nitrogen.
        // For a urine:plasma urea ratio of 10 and creatinine ratio of 40,
        // FEUrea is 25% whichever specimen reports mass concentration.
        for (urine, plasma, urine_unit, plasma_unit) in [
            (600.6, 28.0, UreaUnit::UreaMgDl, UreaUnit::UreaNitrogenMgDl),
            (100.0, 60.06, UreaUnit::MmolL, UreaUnit::UreaMgDl),
        ] {
            let mut input = inp(urine, plasma, 80.0, 2.0);
            input.urine_urea_unit = Some(urine_unit);
            input.plasma_urea_unit = Some(plasma_unit);
            assert_eq!(build_response(&input).unwrap().result, "25.0");
        }
    }

    #[test]
    fn matching_urea_nitrogen_units_cancel_at_the_reporting_boundary() {
        // (665 × 2) / (190 × 20) × 100 = 35%. Converting both nitrogen
        // concentrations to mmol/L first can move the ratio just below 35%.
        let mut input = inp(665.0, 190.0, 20.0, 2.0);
        input.urine_urea_unit = Some(UreaUnit::UreaNitrogenMgDl);
        input.plasma_urea_unit = Some(UreaUnit::UreaNitrogenMgDl);
        let r = build_response(&input).unwrap();
        assert_eq!(r.result, "35.0");
        assert_eq!(r.working["category"], "indeterminate");
    }

    #[test]
    fn refuses_negative_concentrations_and_uncalculable_ratios() {
        for input in [
            inp(-1.0, 10.0, 80.0, 2.0),
            inp(100.0, -1.0, 80.0, 2.0),
            inp(100.0, 10.0, -1.0, 2.0),
            inp(100.0, 10.0, 80.0, -1.0),
            inp(f64::MAX, 10.0, 80.0, 2.0),
            inp(1.0, f64::MAX, 80.0, 2.0),
        ] {
            assert!(compute(&input).is_err(), "{input:?}");
        }
    }

    #[test]
    fn output_categories_and_unit_warning_follow_the_reported_fraction() {
        // Exercise the existing reporting contract. With this pair of
        // creatinines and plasma urea, urine urea numerically equals FEUrea %.
        for (value, category, wording) in [
            (34.0, "pre_renal", "pre-renal"),
            (35.0, "indeterminate", "indeterminate"),
            (49.0, "indeterminate", "indeterminate"),
            (50.0, "intrinsic", "intrinsic"),
            (100.0, "intrinsic", "intrinsic"),
            (101.0, "check_inputs", "check the units"),
        ] {
            let r = build_response(&inp(value, 10.0, 20.0, 2.0)).unwrap();
            assert_eq!(r.result, format!("{value:.1}"));
            assert_eq!(r.working["category"], category);
            assert!(r.interpretation.contains(wording));
        }
    }

    #[test]
    fn prerenal_low_feurea() {
        // U_urea=300, P_urea=10, U_Cr=120, P_Cr=2.0 -> (300*2)/(10*120)*100 = 50%... adjust for a clearly low case
        let o = compute(&inp(150.0, 10.0, 120.0, 2.0)).unwrap();
        assert!(
            (o.feurea_percent - 25.0).abs() < 0.01,
            "got {}",
            o.feurea_percent
        );
        assert!(o.interpretation.contains("pre-renal"));
    }

    #[test]
    fn intrinsic_high_feurea() {
        let o = compute(&inp(240.0, 10.0, 60.0, 2.0)).unwrap();
        assert!(o.feurea_percent >= 50.0, "got {}", o.feurea_percent);
        assert!(o.interpretation.contains("intrinsic"));
    }

    #[test]
    fn rejects_zero_inputs() {
        assert!(compute(&inp(0.0, 10.0, 120.0, 2.0)).is_err());
        assert!(compute(&inp(150.0, 0.0, 120.0, 2.0)).is_err());
        assert!(compute(&inp(150.0, 10.0, 0.0, 2.0)).is_err());
        assert!(compute(&inp(150.0, 10.0, 120.0, 0.0)).is_err());
    }

    #[test]
    fn dynamic_calculate_matches_typed() {
        let value = json!({
            "urine_urea": 150.0, "plasma_urea": 10.0, "urine_creatinine": 120.0, "plasma_creatinine": 2.0
        });
        let dynamic = Feurea.calculate(&value).unwrap();
        let typed = build_response(&inp(150.0, 10.0, 120.0, 2.0)).unwrap();
        assert_eq!(dynamic, typed);
    }

    #[test]
    fn rejects_missing_required_field() {
        assert!(
            Feurea
                .calculate(&json!({"urine_urea": 150.0, "plasma_urea": 10.0}))
                .is_err()
        );
    }
}
