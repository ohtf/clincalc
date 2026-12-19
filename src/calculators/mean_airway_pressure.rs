// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! CALC-132: Two-level rectangular pressure-time estimate, not measured Paw.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::neonatal::{parse_object, positive, response, within};
use crate::{CalcError, CalculationResponse, Calculator, CalculatorLicense};

pub const NAME: &str = "mean_airway_pressure";
pub const REFERENCE: &str = "Boros SJ. Variations in inspiratory:expiratory ratio and airway pressure wave form during mechanical ventilation. J Pediatr. 1979;94:114-117. PMID 758387. This estimate is the area of two rectangular pressure-time phases divided by cycle time.";
pub const LICENSE: CalculatorLicense = CalculatorLicense::new(
    "Independent implementation of a pressure-time average; no source figures or text reproduced",
    "https://pubmed.ncbi.nlm.nih.gov/758387/",
);

// NeoMate input guards, not recommended ventilator settings.
const MAX_PRESSURE_CM_H2O: f64 = 80.0;
const MAX_PHASE_SECONDS: f64 = 30.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeanAirwayPressureInput {
    pub pip_cm_h2o: f64,
    pub peep_cm_h2o: f64,
    pub inspiratory_time_s: f64,
    pub expiratory_time_s: f64,
    pub square_wave_confirmed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeanAirwayPressureOutcome {
    pub estimated_cm_h2o: f64,
    pub inspiratory_fraction: f64,
}

pub fn compute(input: &MeanAirwayPressureInput) -> Result<MeanAirwayPressureOutcome, CalcError> {
    if !input.square_wave_confirmed {
        return Err(CalcError::InvalidInput(
            "the rectangular pressure waveform assumption must be confirmed".into(),
        ));
    }
    within("pip_cm_h2o", input.pip_cm_h2o, 0.0, MAX_PRESSURE_CM_H2O)?;
    within("peep_cm_h2o", input.peep_cm_h2o, 0.0, input.pip_cm_h2o)?;
    for (name, time) in [
        ("inspiratory_time_s", input.inspiratory_time_s),
        ("expiratory_time_s", input.expiratory_time_s),
    ] {
        positive(name, time)?;
        within(name, time, 0.0, MAX_PHASE_SECONDS)?;
    }
    let inspiratory_fraction =
        input.inspiratory_time_s / (input.inspiratory_time_s + input.expiratory_time_s);
    let estimated_cm_h2o =
        input.peep_cm_h2o + (input.pip_cm_h2o - input.peep_cm_h2o) * inspiratory_fraction;
    Ok(MeanAirwayPressureOutcome {
        estimated_cm_h2o,
        inspiratory_fraction,
    })
}

pub fn build_response(input: &MeanAirwayPressureInput) -> Result<CalculationResponse, CalcError> {
    let outcome = compute(input)?;
    Ok(response(
        NAME,
        outcome.estimated_cm_h2o,
        "cmH2O",
        "Settings-derived estimate assuming PIP holds throughout inspiration and PEEP throughout expiration. Not measured mean airway pressure. Not for other waveforms or high-frequency ventilation; use the ventilator-reported mean airway pressure for oxygenation index.",
        REFERENCE,
        [
            ("pip_cm_h2o", json!(input.pip_cm_h2o)),
            ("peep_cm_h2o", json!(input.peep_cm_h2o)),
            ("inspiratory_time_s", json!(input.inspiratory_time_s)),
            ("expiratory_time_s", json!(input.expiratory_time_s)),
            ("inspiratory_fraction", json!(outcome.inspiratory_fraction)),
            ("square_wave_confirmed", json!(true)),
        ],
    ))
}

pub struct MeanAirwayPressure;

impl Calculator for MeanAirwayPressure {
    fn name(&self) -> &'static str {
        NAME
    }
    fn title(&self) -> &'static str {
        "Mean Airway Pressure Estimate (Square Wave)"
    }
    fn description(&self) -> &'static str {
        "Estimates mean airway pressure from two pressure levels and phase durations assuming a rectangular waveform; not a measurement."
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
            "title": "MeanAirwayPressureInput", "type": "object", "additionalProperties": false,
            "required": ["pip_cm_h2o", "peep_cm_h2o", "inspiratory_time_s", "expiratory_time_s", "square_wave_confirmed"],
            "properties": {
                "pip_cm_h2o": {"type": "number", "minimum": 0, "maximum": MAX_PRESSURE_CM_H2O},
                "peep_cm_h2o": {"type": "number", "minimum": 0, "maximum": MAX_PRESSURE_CM_H2O, "description": "Cannot exceed PIP."},
                "inspiratory_time_s": {"type": "number", "exclusiveMinimum": 0, "maximum": MAX_PHASE_SECONDS},
                "expiratory_time_s": {"type": "number", "exclusiveMinimum": 0, "maximum": MAX_PHASE_SECONDS},
                "square_wave_confirmed": {"type": "boolean", "const": true, "description": "Explicitly confirm that the waveform is approximated by PIP throughout inspiration and PEEP throughout expiration. Not for high-frequency ventilation."}
            }
        })
    }
    fn calculate(&self, input: &Value) -> Result<CalculationResponse, CalcError> {
        build_response(&parse_object(input)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECTANGLE: MeanAirwayPressureInput = MeanAirwayPressureInput {
        pip_cm_h2o: 25.0,
        peep_cm_h2o: 5.0,
        inspiratory_time_s: 0.5,
        expiratory_time_s: 1.5,
        square_wave_confirmed: true,
    };

    #[test]
    fn integrates_the_two_rectangles() {
        // Boros distinguishes squared and triangular waves. For this
        // synthetic squared cycle the area is 20 cmH2O·s over 2 seconds.
        let outcome = compute(&RECTANGLE).unwrap();
        assert_eq!(outcome.estimated_cm_h2o, 10.0);
        assert_eq!(outcome.inspiratory_fraction, 0.25);
        assert_eq!(
            compute(&MeanAirwayPressureInput {
                pip_cm_h2o: 5.0,
                ..RECTANGLE
            })
            .unwrap()
            .estimated_cm_h2o,
            5.0
        );
    }

    #[test]
    fn phase_limit_applies_to_each_time_independently() {
        // Existing input contract, not a recommended ventilation setting.
        for (inspiration, expiration, accepted) in
            [(30.0, 30.0, true), (30.01, 1.0, false), (1.0, 30.01, false)]
        {
            let input = MeanAirwayPressureInput {
                inspiratory_time_s: inspiration,
                expiratory_time_s: expiration,
                ..RECTANGLE
            };
            assert_eq!(compute(&input).is_ok(), accepted, "{input:?}");
        }
    }

    #[test]
    fn rejects_unconfirmed_waveform_and_invalid_settings() {
        for input in [
            MeanAirwayPressureInput {
                square_wave_confirmed: false,
                ..RECTANGLE
            },
            MeanAirwayPressureInput {
                peep_cm_h2o: 26.0,
                ..RECTANGLE
            },
            MeanAirwayPressureInput {
                inspiratory_time_s: 0.0,
                ..RECTANGLE
            },
            MeanAirwayPressureInput {
                expiratory_time_s: f64::NAN,
                ..RECTANGLE
            },
            MeanAirwayPressureInput {
                pip_cm_h2o: 81.0,
                ..RECTANGLE
            },
        ] {
            assert!(compute(&input).is_err(), "{input:?}");
        }
        assert!(MeanAirwayPressure.calculate(&json!({"pip_cm_h2o":25,"peep_cm_h2o":5,"inspiratory_time_s":0.5,"expiratory_time_s":1.5})).is_err());
    }
}
