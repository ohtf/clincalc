// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! FeverPAIN score for acute sore throat.
//!
//! Five-item score. Isolation rates and prescribing options follow NICE NG84.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::calculator::{CalcError, Calculator};
use crate::license::CalculatorLicense;
use crate::response::CalculationResponse;

/// Machine name.
pub const NAME: &str = "feverpain";

/// Distribution licence for the algorithm (the score is a published clinical
/// method, implemented here from the open-access NIHR HTA report).
pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Public-domain method - implemented from the primary literature (NIHR HTA, open access)",
    "https://www.ncbi.nlm.nih.gov/books/NBK261544/",
);

/// Score and prescribing guidance.
pub const REFERENCE: &str = "Little P et al. PRISM. BMJ. 2013;347:f5806. doi:10.1136/bmj.f5806. NICE NG84, 1.1.2 and 1.1.6-1.1.13.";

/// The five FeverPAIN criteria, each worth one point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeverPainInput {
    /// **F** - Fever in the last 24 hours.
    pub fever: bool,
    /// **P** - Purulence (pus on the tonsils).
    pub purulence: bool,
    /// **A** - Attended within 3 days of symptom onset.
    pub attend_rapidly: bool,
    /// **I** - Severely inflamed tonsils.
    pub inflamed_tonsils: bool,
    /// **N** - Both cough and coryza are absent.
    pub absence_of_cough: bool,
}

/// Historical score band names. These are not prescribing instructions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    NoAntibiotic,
    DelayedAntibiotic,
    ImmediateAntibiotic,
}

impl Band {
    /// Stable slug matching the web calculator's `level` value.
    pub fn slug(self) -> &'static str {
        match self {
            Band::NoAntibiotic => "no-rx",
            Band::DelayedAntibiotic => "delayed",
            Band::ImmediateAntibiotic => "immediate",
        }
    }
}

/// The computed outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeverPainOutcome {
    pub score: u8,
    pub band: Band,
    /// Estimated streptococcus isolation rate for this score band.
    pub streptococcus_rate: &'static str,
    /// Short prescribing recommendation.
    pub recommendation: &'static str,
    pub interpretation: String,
}

/// Pure scoring using the five criteria and isolation ranges in NICE NG84.
pub fn compute(input: FeverPainInput) -> FeverPainOutcome {
    let criteria = [
        input.fever,
        input.purulence,
        input.attend_rapidly,
        input.inflamed_tonsils,
        input.absence_of_cough,
    ];
    let score = criteria.iter().filter(|met| **met).count() as u8;

    let (band, streptococcus_rate, recommendation) = match score {
        0 | 1 => (Band::NoAntibiotic, "13–18%", "Usually no antibiotic"),
        2 | 3 => (
            Band::DelayedAntibiotic,
            "34–40%",
            "Consider no antibiotic or a back-up prescription",
        ),
        _ => (
            Band::ImmediateAntibiotic,
            "62–65%",
            "Consider an immediate or back-up antibiotic prescription",
        ),
    };

    let interpretation = format!(
        "A score of {score} is associated with {streptococcus_rate} isolation of streptococcus. \
For uncomplicated sore throat: {recommendation} (NICE NG84). Systemic illness, serious complications \
or high risk of complications require separate assessment regardless of score. PRISM studied ages \
3 and over. For fever in children under 5, see NICE NG143."
    );
    FeverPainOutcome {
        score,
        band,
        streptococcus_rate,
        recommendation,
        interpretation,
    }
}

/// Build the dispatchable [`CalculationResponse`] from typed inputs.
pub fn build_response(input: FeverPainInput) -> CalculationResponse {
    let o = compute(input);

    let mut working = Map::new();
    working.insert("score".into(), json!(o.score));
    working.insert("level".into(), json!(o.band.slug()));
    working.insert("fever_criterion".into(), json!(input.fever));
    working.insert("purulence_criterion".into(), json!(input.purulence));
    working.insert(
        "attend_rapidly_criterion".into(),
        json!(input.attend_rapidly),
    );
    working.insert("inflamed_criterion".into(), json!(input.inflamed_tonsils));
    working.insert("no_cough_criterion".into(), json!(input.absence_of_cough));
    working.insert("streptococcus_rate".into(), json!(o.streptococcus_rate));
    working.insert("prescribing_recommendation".into(), json!(o.recommendation));

    CalculationResponse {
        calculator: NAME.to_string(),
        result: json!(o.score),
        interpretation: o.interpretation,
        working,
        reference: REFERENCE.to_string(),
    }
}

/// Unit struct implementing the dynamic [`Calculator`] surface.
pub struct FeverPain;

impl Calculator for FeverPain {
    fn name(&self) -> &'static str {
        NAME
    }

    fn title(&self) -> &'static str {
        "FeverPAIN Score"
    }

    fn description(&self) -> &'static str {
        "Five criteria for acute sore throat. PRISM studied adults and children aged 3 and over."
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
            "title": "FeverPainInput",
            "type": "object",
            "additionalProperties": false,
            "required": ["fever", "purulence", "attend_rapidly", "inflamed_tonsils", "absence_of_cough"],
            "properties": {
                "fever": { "type": "boolean", "description": "Fever in the last 24 hours" },
                "purulence": { "type": "boolean", "description": "Purulence (pus on the tonsils)" },
                "attend_rapidly": { "type": "boolean", "description": "Attended within 3 days of symptom onset" },
                "inflamed_tonsils": { "type": "boolean", "description": "Severely inflamed tonsils" },
                "absence_of_cough": { "type": "boolean", "description": "Both cough and coryza are absent" }
            }
        })
    }

    fn calculate(&self, input: &Value) -> Result<CalculationResponse, CalcError> {
        let parsed: FeverPainInput = serde_json::from_value(input.clone())
            .map_err(|e| CalcError::InvalidInput(e.to_string()))?;
        Ok(build_response(parsed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(f: bool, p: bool, a: bool, i: bool, n: bool) -> FeverPainInput {
        FeverPainInput {
            fever: f,
            purulence: p,
            attend_rapidly: a,
            inflamed_tonsils: i,
            absence_of_cough: n,
        }
    }

    #[test]
    fn score_zero_is_no_antibiotic() {
        let o = compute(input(false, false, false, false, false));
        assert_eq!(o.score, 0);
        assert_eq!(o.band, Band::NoAntibiotic);
        assert_eq!(o.streptococcus_rate, "13–18%");
    }

    #[test]
    fn score_one_is_still_no_antibiotic() {
        let o = compute(input(true, false, false, false, false));
        assert_eq!(o.score, 1);
        assert_eq!(o.band, Band::NoAntibiotic);
    }

    #[test]
    fn scores_two_and_three_retain_the_delayed_band_identifier() {
        assert_eq!(
            compute(input(true, true, false, false, false)).band,
            Band::DelayedAntibiotic
        );
        assert_eq!(
            compute(input(true, true, true, false, false)).band,
            Band::DelayedAntibiotic
        );
    }

    #[test]
    fn scores_four_and_five_retain_the_immediate_band_identifier() {
        assert_eq!(
            compute(input(true, true, true, true, false)).band,
            Band::ImmediateAntibiotic
        );
        let o = compute(input(true, true, true, true, true));
        assert_eq!(o.score, 5);
        assert_eq!(o.band, Band::ImmediateAntibiotic);
        assert_eq!(o.streptococcus_rate, "62–65%");
    }

    #[test]
    fn response_carries_criteria_and_reference() {
        let r = build_response(input(true, false, true, false, true));
        assert_eq!(r.calculator, "feverpain");
        assert_eq!(r.result, json!(3));
        assert_eq!(r.working["level"], json!("delayed"));
        assert!(r.interpretation.contains("no antibiotic or a back-up"));
        for high in [false, true] {
            let r = build_response(input(high, high, high, high, high));
            assert!(r.interpretation.contains("regardless of score"));
            assert!(r.interpretation.contains("under 5, see NICE NG143"));
            assert!(!r.interpretation.contains("48 hours"));
            assert_eq!(r.interpretation.contains("back-up"), high);
        }
        assert_eq!(r.working["fever_criterion"], json!(true));
        assert_eq!(r.working["purulence_criterion"], json!(false));
        assert!(r.reference.contains("Little P"));
    }

    #[test]
    fn dynamic_calculate_matches_typed() {
        let value = json!({
            "fever": true, "purulence": true, "attend_rapidly": true,
            "inflamed_tonsils": true, "absence_of_cough": true
        });
        let dynamic = FeverPain.calculate(&value).unwrap();
        let typed = build_response(input(true, true, true, true, true));
        assert_eq!(dynamic, typed);
    }

    #[test]
    fn dynamic_calculate_rejects_garbage() {
        assert!(FeverPain.calculate(&json!({ "fever": "yes" })).is_err());
    }
}
