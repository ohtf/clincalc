// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! FINDRISC - Finnish Diabetes Risk Score.
//!
//! Eight-item questionnaire predicting 10-year risk of type 2 diabetes.
//! Uses the eight-item assessment form. The 2003 study described an earlier score.
//!
//! Items and points:
//!  1. Age: <45=0, 45-54=2, 55-64=3, ≥65=4
//!  2. BMI: <25=0, 25-30=1, >30=3
//!  3. Waist circumference (sex-specific):
//!     Men:   <94 cm=0, 94-102=3, >102=4
//!     Women: <80 cm=0, 80-88=3, >88=4
//!  4. Physical activity ≥30 min/day: yes=0, no=2
//!  5. Daily fruit/vegetables/berries: yes=0, no=1
//!  6. Ever taken regular medication for high blood pressure: no=0, yes=2
//!  7. History of high blood glucose: no=0, yes=5
//!  8. Type 1 or type 2 diabetes in a parent, sibling or child=5;
//!     otherwise grandparent, aunt, uncle or first cousin=3; otherwise 0
//!
//! Score 0-26, five risk bands.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::calculator::{CalcError, Calculator};
use crate::license::CalculatorLicense;
use crate::response::CalculationResponse;

pub const NAME: &str = "findrisc";

pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Public-domain method - implemented from the primary literature",
    "https://carpha.org/Portals/0/FINDRISC.pdf",
);

pub const REFERENCE: &str = "Tuomilehto J, Lindström J. Type 2 Diabetes Risk Assessment Form \
(eight items). https://carpha.org/Portals/0/FINDRISC.pdf";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sex {
    Male,
    Female,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FamilyHistory {
    /// No type 1 or type 2 diabetes in the listed relatives (0 points)
    None,
    /// Legacy key for grandparent, aunt, uncle or first cousin only (3 points)
    SecondDegree,
    /// Parent, sibling or child, regardless of other relatives (5 points)
    FirstDegree,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FindriscInput {
    pub sex: Sex,
    pub age: u8,
    /// BMI (kg/m²)
    pub bmi: f64,
    /// Waist circumference in cm
    pub waist_cm: f64,
    /// Usually active ≥30 minutes per day, including normal daily activity
    pub physically_active: bool,
    /// Eats vegetables, fruit, or berries every day
    pub daily_vegetables_fruit: bool,
    /// Ever taken regular medication for high blood pressure
    pub antihypertensive_medication: bool,
    /// History of high blood glucose (incl. during pregnancy)
    pub high_blood_glucose_history: bool,
    pub family_history: FamilyHistory,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FindriscOutcome {
    pub score: u8,
    pub component_points: [(&'static str, u8); 8],
    pub risk_band: &'static str,
    pub ten_year_risk: &'static str,
    pub interpretation: String,
}

pub fn compute(input: &FindriscInput) -> Result<FindriscOutcome, CalcError> {
    super::check_adult_age(input.age)?;
    if input.bmi <= 0.0 || !input.bmi.is_finite() {
        return Err(CalcError::InvalidInput("bmi must be positive".into()));
    }
    if input.waist_cm <= 0.0 || !input.waist_cm.is_finite() {
        return Err(CalcError::InvalidInput("waist_cm must be positive".into()));
    }

    let age_pts: u8 = if input.age < 45 {
        0
    } else if input.age < 55 {
        2
    } else if input.age < 65 {
        3
    } else {
        4
    };

    let bmi_pts: u8 = if input.bmi < 25.0 {
        0
    } else if input.bmi <= 30.0 {
        1
    } else {
        3
    };

    let waist_pts: u8 = match input.sex {
        Sex::Male => {
            if input.waist_cm < 94.0 {
                0
            } else if input.waist_cm <= 102.0 {
                3
            } else {
                4
            }
        }
        Sex::Female => {
            if input.waist_cm < 80.0 {
                0
            } else if input.waist_cm <= 88.0 {
                3
            } else {
                4
            }
        }
    };

    let activity_pts: u8 = if input.physically_active { 0 } else { 2 };
    let diet_pts: u8 = if input.daily_vegetables_fruit { 0 } else { 1 };
    let antihyp_pts: u8 = if input.antihypertensive_medication {
        2
    } else {
        0
    };
    let glucose_pts: u8 = if input.high_blood_glucose_history {
        5
    } else {
        0
    };
    let family_pts: u8 = match input.family_history {
        FamilyHistory::None => 0,
        FamilyHistory::SecondDegree => 3,
        FamilyHistory::FirstDegree => 5,
    };

    let component_points = [
        ("age", age_pts),
        ("bmi", bmi_pts),
        ("waist_cm", waist_pts),
        ("physically_active", activity_pts),
        ("daily_vegetables_fruit", diet_pts),
        ("antihypertensive_medication", antihyp_pts),
        ("high_blood_glucose_history", glucose_pts),
        ("family_history", family_pts),
    ];
    let score = component_points.iter().map(|(_, points)| points).sum();

    let (risk_band, ten_year_risk) = match score {
        0..=6 => ("Low", "approximately 1 in 100"),
        7..=11 => ("Slightly elevated", "approximately 1 in 25"),
        12..=14 => ("Moderate", "approximately 1 in 6"),
        15..=20 => ("High", "approximately 1 in 3"),
        _ => ("Very high", "approximately 1 in 2"),
    };

    let interpretation = format!(
        "FINDRISC score {score}/26 - {risk_band} risk of developing type 2 diabetes. \
The eight-item form estimates {ten_year_risk} over 10 years for this group. \
This screening estimate cannot diagnose or exclude diabetes."
    );

    Ok(FindriscOutcome {
        score,
        component_points,
        risk_band,
        ten_year_risk,
        interpretation,
    })
}

pub fn build_response(input: &FindriscInput) -> Result<CalculationResponse, CalcError> {
    let o = compute(input)?;

    let mut working = Map::new();
    working.insert("findrisc_score".into(), json!(o.score));
    working.insert(
        "component_points".into(),
        json!(
            o.component_points
                .into_iter()
                .collect::<std::collections::BTreeMap<_, _>>()
        ),
    );
    working.insert("risk_band".into(), json!(o.risk_band));
    working.insert("ten_year_risk".into(), json!(o.ten_year_risk));

    Ok(CalculationResponse {
        calculator: NAME.to_string(),
        result: json!(o.score),
        interpretation: o.interpretation,
        working,
        reference: REFERENCE.to_string(),
    })
}

pub struct Findrisc;

impl Calculator for Findrisc {
    fn name(&self) -> &'static str {
        NAME
    }

    fn title(&self) -> &'static str {
        "FINDRISC (Finnish Diabetes Risk Score)"
    }

    fn description(&self) -> &'static str {
        "Predicts 10-year risk of type 2 diabetes using 8 lifestyle and clinical items (score 0-26)."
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
            "title": "FindriscInput",
            "type": "object",
            "additionalProperties": false,
            "required": ["sex", "age", "bmi", "waist_cm", "physically_active",
                         "daily_vegetables_fruit", "antihypertensive_medication",
                         "high_blood_glucose_history", "family_history"],
            "properties": {
                "sex": {
                    "type": "string",
                    "enum": ["male", "female"],
                    "description": "Sex (used for sex-specific waist circumference thresholds)"
                },
                "age": {
                    "type": "integer",
                    "minimum": 18,
                    "maximum": 120,
                    "description": "Age in years (<45=0, 45-54=2, 55-64=3, ≥65=4 points)"
                },
                "bmi": {
                    "type": "number",
                    "exclusiveMinimum": 0,
                    "description": "Body mass index in kg/m² (<25=0, 25-30=1, >30=3 points)"
                },
                "waist_cm": {
                    "type": "number",
                    "exclusiveMinimum": 0,
                    "description": "Waist circumference in cm below the ribs, usually at navel level (sex-specific thresholds apply)"
                },
                "physically_active": {
                    "type": "boolean",
                    "description": "Usually active for at least 30 minutes a day, including normal daily activity (true=0, false=2 points)"
                },
                "daily_vegetables_fruit": {
                    "type": "boolean",
                    "description": "Eats vegetables, fruit, or berries every day (true=0, false=1 point)"
                },
                "antihypertensive_medication": {
                    "type": "boolean",
                    "description": "Ever taken regular medication for high blood pressure, including past treatment (false=0, true=2 points)"
                },
                "high_blood_glucose_history": {
                    "type": "boolean",
                    "description": "History of high blood glucose (including during pregnancy) (false=0, true=5 points)"
                },
                "family_history": {
                    "type": "string",
                    "enum": ["none", "second_degree", "first_degree"],
                    "description": "Type 1 or 2 diabetes: first_degree for parent, sibling or child (5); otherwise second_degree for grandparent, aunt, uncle or first cousin (3); otherwise none (0)"
                }
            }
        })
    }

    fn calculate(&self, input: &Value) -> Result<CalculationResponse, CalcError> {
        let parsed: FindriscInput = serde_json::from_value(input.clone())
            .map_err(|e| CalcError::InvalidInput(e.to_string()))?;
        build_response(&parsed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> FindriscInput {
        FindriscInput {
            sex: Sex::Male,
            age: 40,
            bmi: 22.0,
            waist_cm: 85.0,
            physically_active: true,
            daily_vegetables_fruit: true,
            antihypertensive_medication: false,
            high_blood_glucose_history: false,
            family_history: FamilyHistory::None,
        }
    }

    #[test]
    fn birthdays_and_anthropometric_cutoffs() {
        for (age, points) in [(44, 0), (45, 2), (55, 3), (65, 4)] {
            assert_eq!(
                compute(&FindriscInput { age, ..base() }).unwrap().score,
                points
            );
        }
        for (sex, waist_cm) in [(Sex::Male, 94.0), (Sex::Female, 80.0)] {
            // BMI 25 (+1), waist (+3), age 65 (+4).
            let mut i = FindriscInput {
                sex,
                waist_cm,
                bmi: 25.0,
                age: 65,
                ..base()
            };
            for (glucose, family, score, band) in [
                (false, false, 8, "Slightly elevated"),
                (true, false, 13, "Moderate"),
                (true, true, 18, "High"),
            ] {
                i.high_blood_glucose_history = glucose;
                if family {
                    i.family_history = FamilyHistory::FirstDegree;
                }
                let o = compute(&i).unwrap();
                assert_eq!((o.score, o.risk_band), (score, band));
            }
        }
        assert!(
            compute(&FindriscInput {
                bmi: -1.0,
                ..base()
            })
            .is_err()
        );
        assert!(
            compute(&FindriscInput {
                waist_cm: -1.0,
                ..base()
            })
            .is_err()
        );
    }

    #[test]
    fn seven_starts_the_second_band_on_the_eight_item_form() {
        let mut i = base();
        i.high_blood_glucose_history = true;
        i.bmi = 25.0;
        let six = build_response(&i).unwrap();
        assert_eq!(six.result, 6);
        assert_eq!(six.working["risk_band"], "Low");
        i.bmi = 24.0;
        i.antihypertensive_medication = true;
        let seven = build_response(&i).unwrap();
        assert_eq!(seven.result, 7);
        assert_eq!(seven.working["risk_band"], "Slightly elevated");
        assert_eq!(seven.working["ten_year_risk"], "approximately 1 in 25");
        assert!(seven.interpretation.contains("1 in 25"));
    }

    #[test]
    fn low_risk_young_healthy() {
        let o = compute(&base()).unwrap();
        assert_eq!(o.score, 0);
        assert_eq!(o.risk_band, "Low");
    }

    #[test]
    fn high_risk_scenario() {
        // age≥65 (4) + bmi>30 (3) + waist>102 male (4) + inactive (2) + no veg (1) + antihyp (2) + glucose hx (5) = 21
        let o = compute(&FindriscInput {
            sex: Sex::Male,
            age: 67,
            bmi: 32.0,
            waist_cm: 110.0,
            physically_active: false,
            daily_vegetables_fruit: false,
            antihypertensive_medication: true,
            high_blood_glucose_history: true,
            family_history: FamilyHistory::None,
        })
        .unwrap();
        assert_eq!(o.score, 21);
        assert_eq!(o.risk_band, "Very high");
    }

    #[test]
    fn female_waist_thresholds() {
        // Female waist 82 cm -> 3 pts (80-88 band)
        let o = compute(&FindriscInput {
            sex: Sex::Female,
            waist_cm: 82.0,
            ..base()
        })
        .unwrap();
        assert_eq!(o.score, 3);
    }

    #[test]
    fn first_cousin_uses_the_legacy_three_point_key() {
        // The eight-item form names first cousins alongside grandparents, aunts and uncles.
        let schema = Findrisc.input_schema();
        let history = &schema["properties"]["family_history"];
        assert!(
            history["description"]
                .as_str()
                .unwrap()
                .contains("grandparent, aunt, uncle or first cousin")
        );
        let mut input = serde_json::to_value(base()).unwrap();
        input["family_history"] = json!("second_degree");
        assert_eq!(Findrisc.calculate(&input).unwrap().result, 3);
    }

    #[test]
    fn family_history_first_degree() {
        let o = compute(&FindriscInput {
            family_history: FamilyHistory::FirstDegree,
            ..base()
        })
        .unwrap();
        assert_eq!(o.score, 5);
    }

    #[test]
    fn dynamic_calculate_matches_typed() {
        let b = base();
        let value = json!({
            "sex": "male",
            "age": 40,
            "bmi": 22.0,
            "waist_cm": 85.0,
            "physically_active": true,
            "daily_vegetables_fruit": true,
            "antihypertensive_medication": false,
            "high_blood_glucose_history": false,
            "family_history": "none"
        });
        let dynamic = Findrisc.calculate(&value).unwrap();
        let typed = build_response(&b).unwrap();
        assert_eq!(dynamic, typed);
    }

    #[test]
    fn rejects_invalid_sex() {
        assert!(Findrisc
            .calculate(&json!({"sex": "other", "age": 40, "bmi": 22.0, "waist_cm": 85.0, "physically_active": true, "daily_vegetables_fruit": true, "antihypertensive_medication": false, "high_blood_glucose_history": false, "family_history": "none"}))
            .is_err());
    }
}
