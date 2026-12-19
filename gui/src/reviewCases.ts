// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

// Public synthetic fixtures only. Issue links depend on these IDs: give changed
// inputs a new ID. Never merge URL settings into a case or an issue draft.
export interface ReviewCase {
  calculator: string;
  id: string;
  scenario: string;
  input: Record<string, unknown>;
}

export const reviewCases: ReviewCase[] = [
  {
    calculator: "oxygenation_index",
    id: "mmhg-1",
    scenario: "At arterial sampling, the ventilator reports mean airway pressure 12 cmH₂O and FiO₂ 0.50. Arterial PaO₂ is 60 mmHg.",
    input: { mean_airway_pressure_cm_h2o: 12, fio2_fraction: 0.5, pao2: { value: 60, unit: "mmhg" } },
  },
  {
    calculator: "oxygenation_index",
    id: "kpa-1",
    scenario: "At arterial sampling, the ventilator reports mean airway pressure 12 cmH₂O and FiO₂ 0.50. Arterial PaO₂ is 8 kPa.",
    input: { mean_airway_pressure_cm_h2o: 12, fio2_fraction: 0.5, pao2: { value: 8, unit: "kpa" } },
  },
  {
    calculator: "mean_airway_pressure",
    id: "square-1",
    scenario: "A confirmed square waveform holds 25 cmH₂O for 0.5 seconds during inspiration and 5 cmH₂O for 1.5 seconds during expiration.",
    input: { pip_cm_h2o: 25, peep_cm_h2o: 5, inspiratory_time_s: 0.5, expiratory_time_s: 1.5, square_wave_confirmed: true },
  },
  {
    calculator: "daily_fluid_volume",
    id: "daily-1",
    scenario: "The prescribed fluid volume is 68 mL/kg/day. The recorded weight is 1.5 kg.",
    input: { weight_kg: 1.5, prescribed_ml_per_kg_per_day: 68 },
  },
  {
    calculator: "glucose_infusion_rate",
    id: "fractional-1",
    scenario: "A 1.25 kg infant receives glucose 12.5% w/v at 3 mL/hour.",
    input: { weight_kg: 1.25, glucose_percent_wv: 12.5, rate_ml_per_hour: 3 },
  },
  {
    calculator: "daily_electrolyte_amount",
    id: "daily-1",
    scenario: "The calcium prescription is 1.5 mmol/kg/day. The recorded weight is 0.75 kg.",
    input: { electrolyte: "calcium", weight_kg: 0.75, prescribed_mmol_per_kg_per_day: 1.5 },
  },
];

export function caseHash(example: ReviewCase) {
  return `#${example.calculator}?case=${example.id}`;
}
