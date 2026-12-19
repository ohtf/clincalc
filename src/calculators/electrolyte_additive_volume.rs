// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! CALC-131: Test-only arithmetic candidate. Do not expose before pharmacy review.

use super::neonatal::positive;
use crate::CalcError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AmountUnit {
    Millimole,
    Milligram,
}

#[derive(Debug, Clone, Copy)]
struct AdditiveVolumeInput {
    required_amount: f64,
    required_unit: AmountUnit,
    stock_amount_per_ml: f64,
    stock_unit: AmountUnit,
}

fn compute(input: AdditiveVolumeInput) -> Result<f64, CalcError> {
    if input.required_unit != input.stock_unit {
        return Err(CalcError::InvalidInput(
            "required amount and stock concentration must use the same amount unit".into(),
        ));
    }
    positive("required_amount", input.required_amount)?;
    positive("stock_amount_per_ml", input.stock_amount_per_ml)?;
    let volume_ml = input.required_amount / input.stock_amount_per_ml;
    positive("computed volume", volume_ml)?;
    Ok(volume_ml)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: AdditiveVolumeInput = AdditiveVolumeInput {
        required_amount: 1.25,
        required_unit: AmountUnit::Millimole,
        stock_amount_per_ml: 2.5,
        stock_unit: AmountUnit::Millimole,
    };

    #[test]
    fn cancels_matching_units_without_rounding() {
        // Synthetic dimensional check: (1.25 mmol)/(2.5 mmol/mL) = 0.5 mL.
        assert_eq!(compute(INPUT).unwrap(), 0.5);
        // 1.25 mg / (4 mg/mL) = 0.3125 mL. No preparation limit or rounding.
        assert_eq!(
            compute(AdditiveVolumeInput {
                required_unit: AmountUnit::Milligram,
                stock_unit: AmountUnit::Milligram,
                stock_amount_per_ml: 4.0,
                ..INPUT
            })
            .unwrap(),
            0.3125
        );
    }

    #[test]
    fn rejects_unit_mismatch_and_invalid_numbers() {
        for input in [
            AdditiveVolumeInput {
                stock_unit: AmountUnit::Milligram,
                ..INPUT
            },
            AdditiveVolumeInput {
                required_unit: AmountUnit::Milligram,
                ..INPUT
            },
            AdditiveVolumeInput {
                stock_amount_per_ml: 0.0,
                ..INPUT
            },
            AdditiveVolumeInput {
                required_amount: f64::INFINITY,
                ..INPUT
            },
            AdditiveVolumeInput {
                required_amount: -1.0,
                stock_amount_per_ml: -2.0,
                ..INPUT
            },
            AdditiveVolumeInput {
                required_amount: f64::from_bits(1),
                stock_amount_per_ml: 8.0,
                ..INPUT
            },
            AdditiveVolumeInput {
                required_amount: f64::MAX,
                stock_amount_per_ml: 0.5,
                ..INPUT
            },
        ] {
            assert!(compute(input).is_err(), "{input:?}");
        }
    }

    #[test]
    fn does_not_dispatch_before_pharmacy_review() {
        assert!(crate::get("electrolyte_additive_volume").is_none());
    }
}
