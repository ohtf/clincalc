// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

import { useState } from "react";
import { IconDroplet } from "@tabler/icons-react";

import {
  CalculatorPage,
  Facts,
  inRange,
  NumberField,
  ScoreTile,
  fmt,
  summaryText,
  useCalculation,
  type CalculatorModule,
} from "../kit";

/** Holliday-Segar daily maintenance fluid volume (Holliday & Segar 1957). */

const WEIGHT = { min: 1, max: 150 };

function HollidaySegarCalculator() {
  const [weight, setWeight] = useState<number | null>(null);

  const complete = inRange(weight, WEIGHT.min, WEIGHT.max);
  const calc = useCalculation("holliday_segar", complete ? { weight_kg: weight } : null);

  return (
    <CalculatorPage
      icon={IconDroplet}
      title="Holliday-Segar maintenance fluids"
      badge="Paediatric fluids"
      description="Paediatric maintenance IV fluids. The hourly rate is the daily volume divided by 24. Excludes resuscitation, deficit replacement and ongoing losses. Neonates need separate guidance."
      onReset={() => setWeight(null)}
      calc={calc}
      incomplete="Enter weight to calculate."
      form={
        <NumberField
          label="Weight"
          hint="Daily volume: 100 mL/kg for the first 10 kg, 50 mL/kg for the next 10 kg and 20 mL/kg thereafter."
          unit="kg"
          value={weight}
          onChange={setWeight}
          min={WEIGHT.min}
          max={WEIGHT.max}
          decimals={1}
        />
      }
      result={(r) => <ScoreTile value={fmt(r.working.hourly_ml)} unit="mL/h" />}
      details={(r) => <Facts items={[["Per 24 hours", `${fmt(r.result, 0)} mL`]]} />}
      summary={(r) =>
        summaryText({
          heading: `Holliday-Segar maintenance fluids: ${fmt(r.working.hourly_ml)} mL/h (${fmt(r.result, 0)} mL/24h)`,
          interpretation: r.interpretation,
          findingsTitle: "Measurements",
          findings: [`Weight ${weight} kg`],
        })
      }
    />
  );
}

export const calculator: CalculatorModule = { name: "holliday_segar", Component: HollidaySegarCalculator };
