// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Shared numeric and dispatch checks for the neonatal evaluation calculations.

use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::{CalcError, CalculationResponse};

pub(super) fn parse_object<T: DeserializeOwned>(input: &Value) -> Result<T, CalcError> {
    if !input.is_object() {
        return Err(CalcError::InvalidInput(
            "expected named, unit-specific inputs".into(),
        ));
    }
    serde_json::from_value(input.clone())
        .map_err(|error| CalcError::InvalidInput(error.to_string()))
}

pub(super) fn positive(name: &str, value: f64) -> Result<(), CalcError> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(CalcError::InvalidInput(format!(
            "{name} must be finite and greater than zero"
        )))
    }
}

pub(super) fn within(name: &str, value: f64, min: f64, max: f64) -> Result<(), CalcError> {
    if (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(CalcError::InvalidInput(format!(
            "{name} must be between {min} and {max}"
        )))
    }
}

pub(super) fn response(
    name: &str,
    result: f64,
    unit: &str,
    context: &str,
    reference: &str,
    working: impl IntoIterator<Item = (&'static str, Value)>,
) -> CalculationResponse {
    CalculationResponse {
        calculator: name.into(),
        result: json!(result),
        interpretation: format!(
            "{result} {unit}. {context} For evaluation only, not for clinical use."
        ),
        working: working
            .into_iter()
            .chain([("result_unit", json!(unit))])
            .map(|(key, value)| (key.into(), value))
            .collect(),
        reference: reference.into(),
    }
}
