// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! CALC-133: Conventional neonatal OI, not OSI or a treatment decision.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::blood_gas::MMHG_PER_KPA;
use super::neonatal::{parse_object, positive, response, within};
use crate::{CalcError, CalculationResponse, Calculator, CalculatorLicense};

pub const NAME: &str = "oxygenation_index";
pub const REFERENCE: &str = "Rawat M et al. Oxygen saturation index and severity of hypoxic respiratory failure. Neonatology. 2015;107:161-166. doi:10.1159/000369774. Conventional OI uses FiO2 as a fraction times 100 and arterial PaO2 in mmHg. NIST SP 811 Appendix B.8 for pressure conversion.";
pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Independent implementation of the published calculation; no source text, tables or thresholds reproduced",
    "https://pmc.ncbi.nlm.nih.gov/articles/PMC4405613/",
);

// NeoMate pressure input guard, not an oxygenation threshold.
const MIN_PAO2_MMHG: f64 = 3.0;
const MAX_PAO2_MMHG: f64 = 800.0;
const MIN_FIO2: f64 = 0.21;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArterialPressureUnit {
    Mmhg,
    Kpa,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArterialOxygenPressure {
    pub value: f64,
    pub unit: ArterialPressureUnit,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OxygenationIndexInput {
    pub mean_airway_pressure_cm_h2o: f64,
    pub fio2_fraction: f64,
    pub pao2: ArterialOxygenPressure,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OxygenationIndexOutcome {
    pub index: f64,
    pub pao2_mmhg: f64,
}

pub fn compute(input: &OxygenationIndexInput) -> Result<OxygenationIndexOutcome, CalcError> {
    positive(
        "mean_airway_pressure_cm_h2o",
        input.mean_airway_pressure_cm_h2o,
    )?;
    within("fio2_fraction", input.fio2_fraction, MIN_FIO2, 1.0)?;
    let pao2_mmhg = match input.pao2.unit {
        ArterialPressureUnit::Mmhg => {
            within(
                "pao2 in mmHg",
                input.pao2.value,
                MIN_PAO2_MMHG,
                MAX_PAO2_MMHG,
            )?;
            input.pao2.value
        }
        ArterialPressureUnit::Kpa => {
            within(
                "pao2 in kPa",
                input.pao2.value,
                MIN_PAO2_MMHG / MMHG_PER_KPA,
                MAX_PAO2_MMHG / MMHG_PER_KPA,
            )?;
            // Clamp rounding only at valid unit-conversion endpoints.
            (input.pao2.value * MMHG_PER_KPA).clamp(MIN_PAO2_MMHG, MAX_PAO2_MMHG)
        }
    };
    let index = input.mean_airway_pressure_cm_h2o * (input.fio2_fraction * 100.0 / pao2_mmhg);
    positive("computed oxygenation index", index)?;
    Ok(OxygenationIndexOutcome { index, pao2_mmhg })
}

pub fn build_response(input: &OxygenationIndexInput) -> Result<CalculationResponse, CalcError> {
    let outcome = compute(input)?;
    Ok(response(
        NAME,
        outcome.index,
        "OI",
        "Conventional oxygenation index. Use a contemporaneous arterial PaO2, FiO2 and ventilator-reported mean airway pressure, not mean arterial pressure or a settings-derived estimate. No severity bands or escalation recommendations are applied.",
        REFERENCE,
        [
            (
                "mean_airway_pressure_cm_h2o",
                json!(input.mean_airway_pressure_cm_h2o),
            ),
            ("fio2_fraction", json!(input.fio2_fraction)),
            ("pao2", json!(input.pao2)),
            ("pao2_mmhg", json!(outcome.pao2_mmhg)),
        ],
    ))
}

pub struct OxygenationIndex;

impl Calculator for OxygenationIndex {
    fn name(&self) -> &'static str {
        NAME
    }
    fn title(&self) -> &'static str {
        "Oxygenation Index"
    }
    fn description(&self) -> &'static str {
        "Computes conventional oxygenation index from ventilator-reported mean airway pressure, fractional FiO2 and arterial PaO2 in mmHg or kPa."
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
            "title": "OxygenationIndexInput", "type": "object", "additionalProperties": false,
            "required": ["mean_airway_pressure_cm_h2o", "fio2_fraction", "pao2"],
            "properties": {
                "mean_airway_pressure_cm_h2o": {"type": "number", "exclusiveMinimum": 0, "description": "Measured or ventilator-reported mean airway pressure, not mean arterial pressure."},
                "fio2_fraction": {"type": "number", "minimum": MIN_FIO2, "maximum": 1, "description": "Fraction: enter 0.50 for 50%, not 50."},
                "pao2": {"type": "object", "additionalProperties": false, "required": ["value", "unit"],
                    "description": "Contemporaneous arterial oxygen partial pressure, not oxygen saturation.",
                    "properties": {
                        "value": {"type":"number", "exclusiveMinimum": 0},
                        "unit": {"type":"string", "enum":["mmhg","kpa"]}
                    },
                    "if": {"properties":{"unit":{"const":"mmhg"}}},
                    "then": {"properties":{"value":{"minimum":MIN_PAO2_MMHG,"maximum":MAX_PAO2_MMHG}}},
                    "else": {"properties":{"value":{"minimum":MIN_PAO2_MMHG/MMHG_PER_KPA,"maximum":MAX_PAO2_MMHG/MMHG_PER_KPA}}}
                }
            }
        })
    }
    fn calculate(&self, input: &Value) -> Result<CalculationResponse, CalcError> {
        if input
            .get("pao2")
            .is_some_and(|pressure| !pressure.is_object())
        {
            return Err(CalcError::InvalidInput(
                "pao2 must be an object with a value and unit".into(),
            ));
        }
        build_response(&parse_object(input)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: OxygenationIndexInput = OxygenationIndexInput {
        mean_airway_pressure_cm_h2o: 12.0,
        fio2_fraction: 0.5,
        pao2: ArterialOxygenPressure {
            value: 60.0,
            unit: ArterialPressureUnit::Mmhg,
        },
    };

    #[test]
    fn rawat_equation_matches_independent_kpa_and_mmhg_vectors() {
        // Synthetic inputs using Rawat's equation: 12 × 0.5 × 100 / 60 = 10.
        assert_eq!(compute(&INPUT).unwrap().index, 10.0);
        // From NIST's Pa per mmHg, 60 mmHg = 7.9993432449 kPa.
        let kpa = OxygenationIndexInput {
            pao2: ArterialOxygenPressure {
                value: 7.999_343_244_9,
                unit: ArterialPressureUnit::Kpa,
            },
            ..INPUT
        };
        let result = compute(&kpa).unwrap();
        assert!((result.pao2_mmhg - 60.0).abs() < 1e-10);
        assert!((result.index - 10.0).abs() < 1e-10);
    }

    #[test]
    fn returns_the_index_and_records_arterial_pressure_separately() {
        let response = OxygenationIndex
            .calculate(&json!({
                "mean_airway_pressure_cm_h2o": 12,
                "fio2_fraction": 0.50,
                "pao2": {"value": 60, "unit": "mmhg"}
            }))
            .unwrap();
        assert_eq!(response.result, json!(10.0));
        assert_eq!(response.working["result_unit"], "OI");
        assert_eq!(response.working["pao2_mmhg"], json!(60.0));
    }

    #[test]
    fn rejects_pressure_outside_the_input_range_before_conversion() {
        // Check both sides independently of the engine's bound constants.
        for (unit, value) in [
            ("mmhg", 2.99),
            ("mmhg", 800.01),
            ("kpa", 0.399),
            ("kpa", 106.66),
        ] {
            let input = json!({
                "mean_airway_pressure_cm_h2o": 12,
                "fio2_fraction": 0.50,
                "pao2": {"value": value, "unit": unit}
            });
            assert!(OxygenationIndex.calculate(&input).is_err(), "{input}");
        }
    }

    #[test]
    fn rejects_zero_arterial_oxygen_and_invalid_fractions() {
        for fio2 in [0.20, 1.01, 50.0, f64::NAN] {
            assert!(
                compute(&OxygenationIndexInput {
                    fio2_fraction: fio2,
                    ..INPUT
                })
                .is_err()
            );
        }
        assert!(
            compute(&OxygenationIndexInput {
                pao2: ArterialOxygenPressure {
                    value: 0.0,
                    ..INPUT.pao2
                },
                ..INPUT
            })
            .is_err()
        );
        for value in [3.0, 800.0] {
            let mmhg = OxygenationIndexInput {
                pao2: ArterialOxygenPressure {
                    value,
                    ..INPUT.pao2
                },
                ..INPUT
            };
            let kpa = OxygenationIndexInput {
                pao2: ArterialOxygenPressure {
                    value: value / MMHG_PER_KPA,
                    unit: ArterialPressureUnit::Kpa,
                },
                ..INPUT
            };
            assert_eq!(compute(&mmhg).unwrap().index, compute(&kpa).unwrap().index);
        }
    }

    #[test]
    fn rejects_ambiguous_or_unsupported_pressure_units() {
        for pressure in [
            json!(60),
            json!([60, "mmhg"]),
            json!({"value":60}),
            json!({"value":60,"unit":"cmh2o"}),
            json!({"value":60,"unit":"mmhg","kpa":8}),
        ] {
            assert!(OxygenationIndex.calculate(&json!({"mean_airway_pressure_cm_h2o":12,"fio2_fraction":0.5,"pao2":pressure})).is_err());
        }
    }
}
