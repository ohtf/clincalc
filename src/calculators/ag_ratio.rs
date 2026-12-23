// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Dimensionless albumin/globulin (A/G) ratio from serum concentrations.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::calculator::{CalcError, Calculator};
use crate::license::CalculatorLicense;
use crate::response::CalculationResponse;

pub const NAME: &str = "ag_ratio";
pub const REFERENCE: &str = "A/G = albumin / (total protein - albumin). Park et al. 2020. doi:10.1371/journal.pone.0238421. Reference intervals: Sharma et al. 2024, Table 5. doi:10.1371/journal.pgph.0001865. Screening limitations: Khumalo et al. 2025, Table 2. doi:10.4102/ajlm.v14i1.2505.";
pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Public-domain method - implemented from standard clinical chemistry",
    "https://www.ncbi.nlm.nih.gov/books/NBK204/",
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProteinUnit {
    #[serde(rename = "g/L")]
    GPerL,
    #[serde(rename = "g/dL")]
    GPerDl,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgRatioInput {
    pub total_protein: f64,
    /// Same unit as `total_protein`.
    pub albumin: f64,
    pub unit: ProteinUnit,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AgRatioOutcome {
    pub globulin: f64,
    pub ratio: f64,
    /// Historical grouping for compatibility. No laboratory interval is inferred.
    pub band: &'static str,
}

fn reporting_band(ratio: f64) -> &'static str {
    if ratio < 1.0 {
        "below 1.0 (legacy grouping)"
    } else if ratio > 2.5 {
        "above 2.5 (legacy grouping)"
    } else {
        "within 1.0-2.5 (legacy grouping)"
    }
}

pub fn compute(input: &AgRatioInput) -> Result<AgRatioOutcome, CalcError> {
    let (protein_min, protein_max) = match input.unit {
        ProteinUnit::GPerL => (20.0, 140.0),
        ProteinUnit::GPerDl => (2.0, 14.0),
    };
    validate(
        input.total_protein,
        "total_protein",
        protein_min,
        protein_max,
    )?;
    validate(input.albumin, "albumin", protein_min * 0.1, protein_max)?;
    if input.albumin >= input.total_protein {
        return Err(CalcError::InvalidInput(
            "albumin must be lower than total_protein".to_string(),
        ));
    }

    let globulin = input.total_protein - input.albumin;
    let mut ratio = input.albumin / globulin;
    // Decimal input conversion, subtraction and division can put an exact
    // 2.5 a few floating-point steps above it (e.g. 4.15 / (5.81 - 4.15)).
    if (ratio - 2.5).abs() <= 4.0 * f64::EPSILON * 2.5 {
        ratio = 2.5;
    }

    Ok(AgRatioOutcome {
        globulin,
        ratio,
        band: reporting_band(ratio),
    })
}

fn validate(value: f64, name: &str, min: f64, max: f64) -> Result<(), CalcError> {
    if !(min..=max).contains(&value) || !value.is_finite() {
        return Err(CalcError::InvalidInput(format!(
            "{name} must be finite and between {min} and {max}"
        )));
    }
    Ok(())
}

pub fn build_response(input: &AgRatioInput) -> Result<CalculationResponse, CalcError> {
    let o = compute(input)?;
    let ratio = super::within_band(o.ratio, round2(o.ratio), reporting_band);
    // Report the same concentration precision in either unit. A positive
    // denominator must never appear to be zero in the working.
    let scale = match input.unit {
        ProteinUnit::GPerL => 100.0,
        ProteinUnit::GPerDl => 1000.0,
    };
    let globulin = super::within_band(o.globulin, (o.globulin * scale).round() / scale, |g| {
        g > 0.0
    });
    let mut working = Map::new();
    working.insert("result_label".into(), json!("A/G ratio"));
    working.insert("globulin".into(), json!(globulin));
    working.insert("globulin_unit".into(), json!(input.unit));
    working.insert("band".into(), json!(o.band));

    let interpretation = format!(
        "A/G ratio {ratio}. Interpret the ratio and protein concentrations using the reporting laboratory's reference intervals. The ratio alone cannot identify or exclude a paraprotein."
    );

    Ok(CalculationResponse {
        calculator: NAME.to_string(),
        result: json!(ratio),
        interpretation,
        working,
        reference: REFERENCE.to_string(),
    })
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub struct AgRatio;
impl Calculator for AgRatio {
    fn name(&self) -> &'static str {
        NAME
    }
    fn title(&self) -> &'static str {
        "Albumin/Globulin (A/G) Ratio"
    }
    fn description(&self) -> &'static str {
        "Calculates globulin and the unitless albumin/globulin ratio from serum total protein and albumin."
    }
    fn reference(&self) -> &'static str {
        REFERENCE
    }
    fn license(&self) -> CalculatorLicense {
        LICENSE
    }
    fn input_schema(&self) -> Value {
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema", "title": "AgRatioInput", "type": "object", "additionalProperties": false,
            "required": ["total_protein", "albumin", "unit"],
            "allOf": [
                { "if": { "properties": { "unit": { "const": "g/L" } } }, "then": { "properties": { "total_protein": { "minimum": 20, "maximum": 140 }, "albumin": { "minimum": 2, "maximum": 140 } } } },
                { "if": { "properties": { "unit": { "const": "g/dL" } } }, "then": { "properties": { "total_protein": { "minimum": 2, "maximum": 14 }, "albumin": { "minimum": 0.2, "maximum": 14 } } } }
            ],
            "properties": {
                "total_protein": { "type": "number", "description": "Total serum protein, in the unit given by unit" },
                "albumin": { "type": "number", "description": "Serum albumin, same unit as total_protein; must be lower than total_protein" },
                "unit": { "type": "string", "enum": ["g/L", "g/dL"], "description": "Unit shared by total_protein and albumin" }
            }
        })
    }
    fn calculate(&self, input: &Value) -> Result<CalculationResponse, CalcError> {
        let parsed: AgRatioInput = serde_json::from_value(input.clone())
            .map_err(|e| CalcError::InvalidInput(e.to_string()))?;
        build_response(&parsed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn historical_middle_band_in_si_units() {
        let out = compute(&AgRatioInput {
            total_protein: 72.0,
            albumin: 42.0,
            unit: ProteinUnit::GPerL,
        })
        .unwrap();
        assert_eq!(out.globulin, 30.0);
        assert_eq!(out.ratio, 1.4);
        assert_eq!(out.band, "within 1.0-2.5 (legacy grouping)");
    }

    #[test]
    fn low_ratio_from_raised_globulin() {
        let out = compute(&AgRatioInput {
            total_protein: 80.0,
            albumin: 30.0,
            unit: ProteinUnit::GPerL,
        })
        .unwrap();
        assert_eq!(out.globulin, 50.0);
        assert_eq!(out.ratio, 0.6);
        assert_eq!(out.band, "below 1.0 (legacy grouping)");
    }

    #[test]
    fn rejects_albumin_not_below_total_protein() {
        assert!(
            compute(&AgRatioInput {
                total_protein: 40.0,
                albumin: 42.0,
                unit: ProteinUnit::GPerL,
            })
            .is_err()
        );
    }

    #[test]
    fn dynamic_calculate_matches_typed() {
        let value = json!({"total_protein": 72.0, "albumin": 42.0, "unit": "g/L"});
        let typed = AgRatioInput {
            total_protein: 72.0,
            albumin: 42.0,
            unit: ProteinUnit::GPerL,
        };
        let dynamic = AgRatio.calculate(&value).unwrap();
        assert_eq!(dynamic, build_response(&typed).unwrap());
    }

    #[test]
    fn rejects_missing_required_field() {
        assert!(
            AgRatio
                .calculate(&json!({"total_protein": 72.0, "albumin": 42.0}))
                .is_err()
        );
    }
}
