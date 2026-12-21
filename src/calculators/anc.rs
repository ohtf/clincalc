// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Absolute neutrophil count (ANC) from white cell count and differential,
//! with CTCAE v5.0 grading where the absolute count suffices.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::calculator::{CalcError, Calculator};
use crate::license::CalculatorLicense;
use crate::response::CalculationResponse;

pub const NAME: &str = "anc";
pub const REFERENCE: &str = "Standard haematology formula: ANC = WBC x (%neutrophils + %bands) / 100. National Cancer Institute. Common Terminology Criteria for Adverse Events (CTCAE) v5.0. 2017. Investigations: Neutrophil count decreased.";
pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Public-domain formula and US-government-work grading criteria - implemented from standard haematology and CTCAE v5.0",
    "https://dctd.cancer.gov/research/ctep-trials/for-sites/adverse-events/ctcae-v5-5x7.pdf",
);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AncInput {
    /// White cell count, x10^9/L (numerically equal to x10^3/uL).
    pub wbc_x10_9_l: f64,
    /// Percentage of neutrophils (segmented/mature forms) on the differential.
    pub neutrophils_percent: f64,
    /// Percentage of band forms on the differential.
    #[serde(default)]
    pub bands_percent: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AncOutcome {
    pub anc_cells_per_ul: f64,
    pub band: &'static str,
}

pub fn compute(input: &AncInput) -> Result<AncOutcome, CalcError> {
    validate(input.wbc_x10_9_l, "wbc_x10_9_l", 0.1, 100.0)?;
    validate(input.neutrophils_percent, "neutrophils_percent", 0.0, 100.0)?;
    validate(input.bands_percent, "bands_percent", 0.0, 50.0)?;
    let total_percent = input.neutrophils_percent + input.bands_percent;
    if total_percent > 100.0 {
        return Err(CalcError::InvalidInput(
            "neutrophils_percent + bands_percent cannot exceed 100".to_string(),
        ));
    }

    let anc_cells_per_ul = input.wbc_x10_9_l * 1000.0 * total_percent / 100.0;
    Ok(AncOutcome {
        anc_cells_per_ul,
        band: band(anc_cells_per_ul),
    })
}

// CTCAE v5.0, Investigations: Neutrophil count decreased. Grade 1
// requires a count below the laboratory's lower limit of normal (LLN).
fn band(count: f64) -> &'static str {
    if count >= 1500.0 {
        "Check reference range (CTCAE grade 1 only if below the laboratory lower limit of normal)"
    } else if count >= 1000.0 {
        "CTCAE grade 2 neutropenia (1000 to <1500/uL)"
    } else if count >= 500.0 {
        "CTCAE grade 3 neutropenia (500 to <1000/uL)"
    } else {
        "CTCAE grade 4 neutropenia (<500/uL)"
    }
}

fn validate(value: f64, name: &str, min: f64, max: f64) -> Result<(), CalcError> {
    if !(min..=max).contains(&value) || !value.is_finite() {
        return Err(CalcError::InvalidInput(format!(
            "{name} must be finite and between {min} and {max}"
        )));
    }
    Ok(())
}

pub fn build_response(input: &AncInput) -> Result<CalculationResponse, CalcError> {
    let o = compute(input)?;
    let mut working = Map::new();
    working.insert("band".into(), json!(o.band));
    working.insert("unit".into(), json!("cells/uL"));

    let result = super::within_band(o.anc_cells_per_ul, round0(o.anc_cells_per_ul), band);
    let interpretation = format!(
        "ANC {result} cells/uL. {}. This grades the neutrophil count only. Suspected febrile neutropenia is a medical emergency requiring urgent assessment and empirical antibiotics per local protocol.",
        o.band
    );

    Ok(CalculationResponse {
        calculator: NAME.to_string(),
        result: json!(result),
        interpretation,
        working,
        reference: REFERENCE.to_string(),
    })
}

fn round0(v: f64) -> f64 {
    v.round()
}

pub struct Anc;
impl Calculator for Anc {
    fn name(&self) -> &'static str {
        NAME
    }
    fn title(&self) -> &'static str {
        "Absolute Neutrophil Count (ANC)"
    }
    fn description(&self) -> &'static str {
        "Absolute neutrophil count from white cell count and differential. Identifies CTCAE v5.0 grades 2-4; grade 1 requires the laboratory reference range."
    }
    fn reference(&self) -> &'static str {
        REFERENCE
    }
    fn license(&self) -> CalculatorLicense {
        LICENSE
    }
    fn input_schema(&self) -> Value {
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema", "title": "AncInput", "type": "object", "additionalProperties": false,
            "required": ["wbc_x10_9_l", "neutrophils_percent"],
            "properties": {
                "wbc_x10_9_l": { "type": "number", "minimum": 0.1, "maximum": 100, "description": "White cell count, x10^9/L" },
                "neutrophils_percent": { "type": "number", "minimum": 0, "maximum": 100, "description": "Segmented/mature neutrophil percentage on the differential" },
                "bands_percent": { "type": "number", "minimum": 0, "maximum": 50, "description": "Optional band-form percentage; defaults to 0 if the differential does not report it" }
            }
        })
    }
    fn calculate(&self, input: &Value) -> Result<CalculationResponse, CalcError> {
        let parsed: AncInput = serde_json::from_value(input.clone())
            .map_err(|e| CalcError::InvalidInput(e.to_string()))?;
        build_response(&parsed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn above_absolute_cutoffs_requires_the_laboratory_reference_range() {
        let out = compute(&AncInput {
            wbc_x10_9_l: 7.5,
            neutrophils_percent: 60.0,
            bands_percent: 0.0,
        })
        .unwrap();
        assert_eq!(out.anc_cells_per_ul, 4500.0);
        assert!(out.band.contains("lower limit of normal"));
    }

    #[test]
    fn severe_neutropenia_with_bands() {
        let out = compute(&AncInput {
            wbc_x10_9_l: 1.0,
            neutrophils_percent: 10.0,
            bands_percent: 5.0,
        })
        .unwrap();
        assert_eq!(out.anc_cells_per_ul, 150.0);
        assert!(out.band.starts_with("CTCAE grade 4"));
    }

    #[test]
    fn ctcae_v5_grades_and_reported_counts_agree_at_each_boundary() {
        // At WBC 2.5 x 10^9/L, each percentage point contributes 25 cells/uL.
        for (percent, expected, label) in [
            (19.99, 499.75, "CTCAE grade 4"),
            (20.0, 500.0, "CTCAE grade 3"),
            (25.3, 633.0, "CTCAE grade 3"),
            (39.99, 999.75, "CTCAE grade 3"),
            (40.0, 1000.0, "CTCAE grade 2"),
            (59.99, 1499.75, "CTCAE grade 2"),
            (60.0, 1500.0, "Check reference range"),
            (100.0, 2500.0, "Check reference range"),
        ] {
            let r = Anc
                .calculate(&json!({"wbc_x10_9_l":2.5, "neutrophils_percent":percent}))
                .unwrap();
            assert_eq!(r.result, expected, "{percent}%");
            assert!(r.working["band"].as_str().unwrap().starts_with(label));
            assert!(
                r.interpretation
                    .starts_with(&format!("ANC {expected} cells/uL. {label}"))
            );
        }
    }

    #[test]
    fn refuses_invalid_counts_and_differentials_independently() {
        for (wbc, neutrophils, bands) in [(0.0, 50.0, 0.0), (2.5, -1.0, 0.0), (2.5, 20.0, 51.0)] {
            assert!(
                compute(&AncInput {
                    wbc_x10_9_l: wbc,
                    neutrophils_percent: neutrophils,
                    bands_percent: bands
                })
                .is_err()
            );
        }
    }

    #[test]
    fn rejects_percentages_exceeding_100() {
        assert!(
            compute(&AncInput {
                wbc_x10_9_l: 7.5,
                neutrophils_percent: 80.0,
                bands_percent: 30.0,
            })
            .is_err()
        );
    }

    #[test]
    fn bands_percent_defaults_to_zero() {
        let value = json!({"wbc_x10_9_l": 7.5, "neutrophils_percent": 60.0});
        let parsed: AncInput = serde_json::from_value(value).unwrap();
        assert_eq!(parsed.bands_percent, 0.0);
    }

    #[test]
    fn dynamic_calculate_matches_typed() {
        let value = json!({"wbc_x10_9_l": 7.5, "neutrophils_percent": 60.0, "bands_percent": 0.0});
        let typed = AncInput {
            wbc_x10_9_l: 7.5,
            neutrophils_percent: 60.0,
            bands_percent: 0.0,
        };
        let dynamic = Anc.calculate(&value).unwrap();
        assert_eq!(dynamic, build_response(&typed).unwrap());
    }

    #[test]
    fn rejects_missing_required_field() {
        assert!(Anc.calculate(&json!({"wbc_x10_9_l": 7.5})).is_err());
    }
}
