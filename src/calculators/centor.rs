// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Centor / McIsaac score for streptococcal pharyngitis.
//!
//! Centor (1981) studied adults. NICE NG84 counts tonsillar exudate.
//! McIsaac (1998, scoring figure) counts swelling or exudate once and
//! adjusts for age. The primary result retains the raw total (-1 to 5).
//! The 1998 study grouped the two extremes with 0 and 4 respectively.
//!
//! McIsaac age modifier:
//!  - Age 3-14: +1
//!  - Age 15-44: 0
//!  - Age 45+: -1
//!
//! NICE NG84 uses unmodified Centor criteria. Do not apply those thresholds
//! or isolation rates to the age-adjusted McIsaac score.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::calculator::{CalcError, Calculator};
use crate::license::CalculatorLicense;
use crate::response::CalculationResponse;

pub const NAME: &str = "centor";

pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Public-domain method - implemented from the primary literature",
    "https://pubmed.ncbi.nlm.nih.gov/9475915/",
);

pub const REFERENCE: &str = "McIsaac WJ, White D, Tannenbaum D, Low DE. A clinical score to reduce unnecessary antibiotic use \
in patients with sore throat. CMAJ. 1998;158(1):75-83. | Centor RM et al. Med Decis Making. \
1981;1(3):239-246. doi:10.1177/0272989X8100100304. See NICE NG84.";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CentorInput {
    /// Patient age in years (required for McIsaac age modifier)
    pub age: u8,
    /// Tonsillar exudate, assessed separately from swelling
    pub tonsillar_exudate: bool,
    /// Tonsillar swelling, with or without exudate (McIsaac only)
    pub tonsillar_swelling: bool,
    /// Tender anterior cervical lymphadenopathy
    pub tender_anterior_cervical_nodes: bool,
    /// Absence of cough (score point for NO cough)
    pub absence_of_cough: bool,
    /// Fever > 38°C (history or measured)
    pub fever: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CentorOutcome {
    pub centor_score: i8,
    /// Raw McIsaac points, before grouping the extremes for analysis.
    pub mcisaac_score: i8,
    pub interpretation: String,
}

pub fn compute(input: &CentorInput) -> Result<CentorOutcome, CalcError> {
    let age_modifier: i8 = if !(3..=120).contains(&input.age) {
        return Err(CalcError::InvalidInput(
            "This implementation requires age 3-120 years".into(),
        ));
    } else if input.age <= 14 {
        1
    } else if input.age <= 44 {
        0
    } else {
        -1
    };

    let shared = i8::from(input.tender_anterior_cervical_nodes)
        + i8::from(input.absence_of_cough)
        + i8::from(input.fever);
    let centor_score = shared + i8::from(input.tonsillar_exudate);
    let mcisaac_score =
        shared + i8::from(input.tonsillar_exudate || input.tonsillar_swelling) + age_modifier;
    let grouping = match mcisaac_score {
        -1 => " This total was grouped as 0 in the 1998 study.",
        5 => " This total was grouped as 4 in the 1998 study.",
        _ => "",
    };
    let swelling = if input.tonsillar_swelling && !input.tonsillar_exudate {
        " Tonsillar swelling alone counts only for McIsaac."
    } else {
        ""
    };
    // A negative >38°C criterion cannot exclude fever, e.g. exactly 38°C.
    let young_child = if input.age < 5 {
        " For fever in children under 5, see NICE NG143."
    } else {
        ""
    };

    let interpretation = format!(
        "Centor score {centor_score}/4; McIsaac raw points {mcisaac_score} (age modifier {age_modifier:+}).{grouping}{swelling} \
NICE NG84 uses the unmodified Centor score, originally derived in adults. Neither score confirms \
group A streptococcal infection or determines antibiotic need. Follow local testing guidance \
and assess systemic illness and complications separately.{young_child}"
    );

    Ok(CentorOutcome {
        centor_score,
        mcisaac_score,
        interpretation,
    })
}

pub fn build_response(input: &CentorInput) -> Result<CalculationResponse, CalcError> {
    let o = compute(input)?;

    let mut working = Map::new();
    working.insert("result_label".into(), json!("McIsaac raw points"));
    working.insert("centor_score".into(), json!(o.centor_score));
    working.insert("mcisaac_score".into(), json!(o.mcisaac_score));

    Ok(CalculationResponse {
        calculator: NAME.to_string(),
        result: json!(o.mcisaac_score),
        interpretation: o.interpretation,
        working,
        reference: REFERENCE.to_string(),
    })
}

pub struct Centor;

impl Calculator for Centor {
    fn name(&self) -> &'static str {
        NAME
    }

    fn title(&self) -> &'static str {
        "Centor / McIsaac Score (Strep Pharyngitis)"
    }

    fn description(&self) -> &'static str {
        "Centor and age-adjusted McIsaac scores for the likelihood of group A streptococcal pharyngitis."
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
            "title": "CentorInput",
            "type": "object",
            "additionalProperties": false,
            "required": ["age", "tonsillar_exudate", "tonsillar_swelling", "tender_anterior_cervical_nodes", "absence_of_cough", "fever"],
            "properties": {
                "age": {
                    "type": "integer",
                    "minimum": 3,
                    "maximum": 120,
                    "description": "Patient age in years (McIsaac age modifier applied: +1 if 3-14, 0 if 15-44, -1 if 45+)"
                },
                "tonsillar_exudate": {
                    "type": "boolean",
                    "description": "Tonsillar exudate present. Swelling alone does not count for Centor (NICE NG84)."
                },
                "tonsillar_swelling": {
                    "type": "boolean",
                    "description": "Tonsillar swelling present. McIsaac counts swelling or exudate once."
                },
                "tender_anterior_cervical_nodes": {
                    "type": "boolean",
                    "description": "Tender anterior cervical lymphadenopathy"
                },
                "absence_of_cough": {
                    "type": "boolean",
                    "description": "Absence of cough (true = no cough present = score point)"
                },
                "fever": {
                    "type": "boolean",
                    "description": "Temperature above 38 degrees C by history or measurement"
                }
            }
        })
    }

    fn calculate(&self, input: &Value) -> Result<CalculationResponse, CalcError> {
        let parsed: CentorInput = serde_json::from_value(input.clone())
            .map_err(|e| CalcError::InvalidInput(e.to_string()))?;
        build_response(&parsed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inp(age: u8, exudate: bool, nodes: bool, no_cough: bool, fever: bool) -> CentorInput {
        CentorInput {
            age,
            tonsillar_exudate: exudate,
            tonsillar_swelling: false,
            tender_anterior_cervical_nodes: nodes,
            absence_of_cough: no_cough,
            fever,
        }
    }

    #[test]
    fn tonsillar_swelling_alone_counts_only_for_mcisaac() {
        // H004, H013. NICE NG84 Centor criteria and McIsaac 1998, Step 1.
        // Age 25, fever above 38°C, no cough, no tender nodes.
        let mut request: Value =
            serde_json::from_str(include_str!("../../examples/centor.json")).unwrap();
        let r = Centor.calculate(&request).unwrap();
        assert_eq!(r.working["centor_score"], 2);
        assert_eq!(r.working["mcisaac_score"], 3);
        assert_eq!(r.result, 3);
        assert!(r.interpretation.contains("Centor score 2/4"));
        assert!(r.interpretation.contains("swelling alone"));

        for (exudate, swelling, centor, mcisaac) in [
            (false, false, 2, 2),
            (true, false, 3, 3),
            (true, true, 3, 3),
        ] {
            request["tonsillar_exudate"] = json!(exudate);
            request["tonsillar_swelling"] = json!(swelling);
            let r = Centor.calculate(&request).unwrap();
            assert_eq!(r.working["centor_score"], centor);
            assert_eq!(r.result, mcisaac);
        }
    }

    #[test]
    fn legacy_combined_tonsil_finding_cannot_be_reused() {
        // A v0.6.1 true could mean swelling without exudate.
        let legacy = json!({
            "age": 25, "tonsillar_exudate": true, "tender_anterior_cervical_nodes": false,
            "absence_of_cough": true, "fever": true
        });
        assert!(Centor.calculate(&legacy).is_err());
        let schema = Centor.input_schema();
        let required = schema["required"].as_array().unwrap();
        for field in ["tonsillar_exudate", "tonsillar_swelling"] {
            assert!(required.contains(&json!(field)));
            assert_eq!(schema["properties"][field]["type"], "boolean");
        }
    }

    #[test]
    fn raw_points_keep_the_1998_study_groups_in_context() {
        // McIsaac 1998, p. 79: the two extremes were grouped with 0 and 4.
        for (age, all, points, group) in [(14, true, 5, 4), (45, false, -1, 0)] {
            let r = build_response(&inp(age, all, all, all, all)).unwrap();
            assert_eq!(r.result, points);
            assert!(r.interpretation.contains(&format!("grouped as {group}")));
        }
        for age in [15, 44] {
            let o = compute(&inp(age, false, false, false, false)).unwrap();
            assert_eq!(o.mcisaac_score, 0);
            assert!(!o.interpretation.contains("grouped as"));
        }
    }

    #[test]
    fn fever_under_five_requires_separate_assessment() {
        // NICE NG84 1.1.2 applies independently of the score.
        for (age, fever, flag) in [(4, true, true), (4, false, true), (5, true, false)] {
            let o = compute(&inp(age, false, false, false, fever)).unwrap();
            assert_eq!(o.interpretation.contains("NG143"), flag);
        }
    }

    #[test]
    fn first_eligible_birthday_changes_the_score_only() {
        for (exudate, nodes, score) in [(false, false, 1), (true, true, 3)] {
            let o = compute(&inp(3, exudate, nodes, false, false)).unwrap();
            assert_eq!(o.mcisaac_score, score);
            assert!(o.interpretation.contains("unmodified Centor"));
            assert!(!o.interpretation.contains('%'));
        }
    }

    #[test]
    fn classic_high_risk_adult() {
        // 25yo, all 4 criteria: Centor 4, McIsaac +0 = 4
        let o = compute(&inp(25, true, true, true, true)).unwrap();
        assert_eq!(o.centor_score, 4);
        assert_eq!(o.mcisaac_score, 4);
        assert!(!o.interpretation.contains("Empiric antibiotic"));
    }

    #[test]
    fn child_age_modifier_plus_one() {
        // 10yo, 3 criteria: Centor 3 + age +1 = McIsaac 4
        let o = compute(&inp(10, true, true, true, false)).unwrap();
        assert_eq!(o.centor_score, 3);
        assert_eq!(o.mcisaac_score, 4);
    }

    #[test]
    fn older_adult_age_modifier_minus_one() {
        // 50yo, 3 criteria: Centor 3 + age -1 = McIsaac 2
        let o = compute(&inp(50, true, true, false, true)).unwrap();
        assert_eq!(o.centor_score, 3);
        assert_eq!(o.mcisaac_score, 2);
        assert!(o.interpretation.contains("local testing"));
    }

    #[test]
    fn low_risk_no_criteria() {
        let o = compute(&inp(30, false, false, false, false)).unwrap();
        assert_eq!(o.centor_score, 0);
        assert_eq!(o.mcisaac_score, 0);
        assert!(!o.interpretation.contains("throat culture not needed"));
    }

    #[test]
    fn enforces_declared_age_range() {
        assert!(compute(&inp(2, true, true, true, true)).is_err());
        assert!(compute(&inp(121, true, true, true, true)).is_err());
    }

    #[test]
    fn dynamic_calculate_matches_typed() {
        let value = json!({
            "age": 25,
            "tonsillar_exudate": true,
            "tonsillar_swelling": false,
            "tender_anterior_cervical_nodes": true,
            "absence_of_cough": true,
            "fever": true
        });
        let dynamic = Centor.calculate(&value).unwrap();
        let typed = build_response(&inp(25, true, true, true, true)).unwrap();
        assert_eq!(dynamic, typed);
    }
}
