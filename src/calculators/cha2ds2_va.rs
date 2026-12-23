// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! CHA₂DS₂-VA score for stroke risk in clinical atrial fibrillation.
//!
//! ESC 2024 section 6 describes female sex as an age-dependent stroke risk
//! modifier. Sex contributes no points to CHA₂DS₂-VA (Table 10).
//!
//! C  Chronic heart failure (1 point)
//! H  Hypertension (1 point)
//! A₂ Age ≥ 75 years (2 points)
//! D  Diabetes mellitus (1 point)
//! S₂ Prior stroke, TIA, or arterial thromboembolism (2 points)
//! V  Vascular disease (ESC Table 10) (1 point)
//! A  Age 65-74 years (1 point)
//!
//! Age ≥ 75 and age 65-74 are mutually exclusive; age ≥ 75 takes priority.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::calculator::{CalcError, Calculator};
use crate::license::CalculatorLicense;
use crate::response::CalculationResponse;

pub const NAME: &str = "cha2ds2_va";

pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Public-domain method - implemented from the primary literature",
    "https://doi.org/10.1093/eurheartj/ehae176",
);

pub const REFERENCE: &str = "Van Gelder IC, Rienstra M, Bunting KV, et al. 2024 ESC Guidelines for the management of atrial \
fibrillation. Eur Heart J. 2024;45(36):3314-3414. doi:10.1093/eurheartj/ehae176";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cha2ds2VaInput {
    /// Patient age in years
    pub age: u8,
    /// Symptoms and signs of heart failure at any LVEF, or asymptomatic LVEF <=40%
    pub congestive_heart_failure: bool,
    /// Current antihypertensive treatment or resting BP >140/90 mmHg on at least two occasions
    pub hypertension: bool,
    /// Type 1 or type 2 diabetes, or glucose-lowering therapy (verify the indication)
    pub diabetes: bool,
    /// Prior stroke, TIA, or arterial thromboembolism
    pub stroke_tia_thromboembolism: bool,
    /// Coronary or peripheral vascular disease as defined in ESC Table 10
    pub vascular_disease: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cha2ds2VaOutcome {
    pub score: u8,
    pub interpretation: String,
}

pub fn compute(input: &Cha2ds2VaInput) -> Result<Cha2ds2VaOutcome, CalcError> {
    super::check_adult_age(input.age)?;
    let mut score: u8 = 0;

    if input.congestive_heart_failure {
        score += 1;
    }
    if input.hypertension {
        score += 1;
    }
    if input.age >= 75 {
        score += 2;
    } else if input.age >= 65 {
        score += 1;
    }
    if input.diabetes {
        score += 1;
    }
    if input.stroke_tia_thromboembolism {
        score += 2;
    }
    if input.vascular_disease {
        score += 1;
    }

    let recommendation = match score {
        0 => "No score-based indication. Check for independent indications.",
        1 => "Oral anticoagulation should be considered.",
        _ => "Oral anticoagulation is recommended for elevated thromboembolic risk.",
    };

    let interpretation = format!(
        "CHA\u{2082}DS\u{2082}-VA score {score}/8 in clinical AF (ESC 2024). {recommendation} \
With hypertrophic cardiomyopathy or cardiac amyloidosis, ESC recommends oral anticoagulation \
regardless of score. Assess bleeding risk, contraindications and patient preferences."
    );

    Ok(Cha2ds2VaOutcome {
        score,
        interpretation,
    })
}

pub fn build_response(input: &Cha2ds2VaInput) -> Result<CalculationResponse, CalcError> {
    let o = compute(input)?;

    let mut working = Map::new();
    working.insert("cha2ds2_va_score".into(), json!(o.score));

    Ok(CalculationResponse {
        calculator: NAME.to_string(),
        result: json!(o.score),
        interpretation: o.interpretation,
        working,
        reference: REFERENCE.to_string(),
    })
}

pub struct Cha2ds2Va;

impl Calculator for Cha2ds2Va {
    fn name(&self) -> &'static str {
        NAME
    }

    fn title(&self) -> &'static str {
        "CHA\u{2082}DS\u{2082}-VA (2024 ESC)"
    }

    fn description(&self) -> &'static str {
        "Stroke risk in clinical atrial fibrillation (ESC 2024). Sex adds no points to this score (0-8)."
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
            "title": "Cha2ds2VaInput",
            "type": "object",
            "additionalProperties": false,
            "required": ["age", "congestive_heart_failure", "hypertension", "diabetes",
                         "stroke_tia_thromboembolism", "vascular_disease"],
            "properties": {
                "age": {
                    "type": "integer",
                    "minimum": 18,
                    "maximum": 120,
                    "description": "Patient age in years (65-74 scores 1, ≥75 scores 2)"
                },
                "congestive_heart_failure": {
                    "type": "boolean",
                    "description": "Symptoms and signs of heart failure at any LVEF, or asymptomatic LVEF <=40% (1 point)"
                },
                "hypertension": {
                    "type": "boolean",
                    "description": "Current antihypertensive treatment or resting BP >140/90 mmHg on at least two occasions (1 point)"
                },
                "diabetes": {
                    "type": "boolean",
                    "description": "Type 1 or type 2 diabetes, or glucose-lowering therapy (1 point). Verify the treatment indication."
                },
                "stroke_tia_thromboembolism": {
                    "type": "boolean",
                    "description": "Prior stroke, TIA, or arterial thromboembolism (2 points)"
                },
                "vascular_disease": {
                    "type": "boolean",
                    "description": "Coronary or peripheral vascular disease per ESC 2024 Table 10 (1 point). Includes angina, prior coronary revascularisation, significant coronary disease on imaging and complex aortic plaque."
                }
            }
        })
    }

    fn calculate(&self, input: &Value) -> Result<CalculationResponse, CalcError> {
        let parsed: Cha2ds2VaInput = serde_json::from_value(input.clone())
            .map_err(|e| CalcError::InvalidInput(e.to_string()))?;
        build_response(&parsed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inp(age: u8, chf: bool, htn: bool, dm: bool, stroke: bool, vasc: bool) -> Cha2ds2VaInput {
        Cha2ds2VaInput {
            age,
            congestive_heart_failure: chf,
            hypertension: htn,
            diabetes: dm,
            stroke_tia_thromboembolism: stroke,
            vascular_disease: vasc,
        }
    }

    #[test]
    fn zero_score_young_no_risk() {
        let o = compute(&inp(50, false, false, false, false, false)).unwrap();
        assert_eq!(o.score, 0);
        assert!(o.interpretation.contains("regardless of score"));
        assert!(o.interpretation.contains("hypertrophic cardiomyopathy"));
        assert!(o.interpretation.contains("cardiac amyloidosis"));
        assert!(!o.interpretation.contains("not recommended"));
        assert!(compute(&inp(17, false, false, false, false, false)).is_err());
    }

    #[test]
    fn esc_table_10_hypertension_and_diabetes_each_add_one_without_a_sex_input() {
        // H004, H013: at age 64 either criterion changes the guidance.
        let schema = Cha2ds2Va.input_schema();
        let properties = &schema["properties"];
        assert!(properties.get("sex").is_none());
        assert!(
            properties["congestive_heart_failure"]["description"]
                .as_str()
                .unwrap()
                .contains("asymptomatic LVEF <=40%")
        );
        let hypertension = properties["hypertension"]["description"].as_str().unwrap();
        assert!(hypertension.contains("Current antihypertensive treatment"));
        assert!(hypertension.contains(">140/90 mmHg on at least two occasions"));
        let diabetes = properties["diabetes"]["description"].as_str().unwrap();
        assert!(diabetes.contains("Type 1 or type 2"));
        assert!(diabetes.contains("glucose-lowering"));

        for (htn, dm, score, guidance) in [
            (true, false, 1, "should be considered"),
            (false, true, 1, "should be considered"),
            (true, true, 2, "is recommended"),
        ] {
            let r = build_response(&inp(64, false, htn, dm, false, false)).unwrap();
            assert_eq!(r.result, score);
            assert!(r.interpretation.contains(guidance));
        }
    }

    #[test]
    fn age_65_74_scores_one() {
        let o = compute(&inp(70, false, false, false, false, false)).unwrap();
        assert!(o.interpretation.contains("should be considered"));
        assert_eq!(o.score, 1);
    }

    #[test]
    fn age_75_scores_two() {
        let o = compute(&inp(75, false, false, false, false, false)).unwrap();
        assert_eq!(o.score, 2);
    }

    #[test]
    fn maximum_score() {
        // Age ≥75 (2) + CHF (1) + HTN (1) + DM (1) + stroke (2) + vasc (1) = 8
        let o = compute(&inp(80, true, true, true, true, true)).unwrap();
        assert_eq!(o.score, 8);
    }

    #[test]
    fn stroke_history_scores_two() {
        let o = compute(&inp(60, false, false, false, true, false)).unwrap();
        assert_eq!(o.score, 2);
        assert!(o.interpretation.contains("recommended"));
    }

    #[test]
    fn dynamic_calculate_matches_typed() {
        let value = json!({
            "age": 70,
            "congestive_heart_failure": true,
            "hypertension": true,
            "diabetes": false,
            "stroke_tia_thromboembolism": false,
            "vascular_disease": false
        });
        let dynamic = Cha2ds2Va.calculate(&value).unwrap();
        let typed = build_response(&inp(70, true, true, false, false, false)).unwrap();
        assert_eq!(dynamic, typed);
    }
}
