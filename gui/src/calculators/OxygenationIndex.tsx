// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

import { useState } from "react";
import { IconLungs } from "@tabler/icons-react";

import {
  BLOOD_GAS_UNITS,
  CalculatorPage,
  ChoiceField,
  NumberField,
  ScoreTile,
  asText,
  inRange,
  pressureInUnit,
  summaryText,
  useCalculation,
  useSetting,
  type CalculatorModule,
} from "../kit";

const settings = { pao2_unit: BLOOD_GAS_UNITS };

function OxygenationIndexCalculator() {
  const [airway, setAirway] = useState<number | null>(null);
  const [fio2, setFio2] = useState<number | null>(null);
  const [pao2, setPao2] = useState<number | null>(null);
  const [unit, setUnit] = useSetting(settings, "pao2_unit");
  const min = pressureInUnit(3, unit);
  const max = pressureInUnit(800, unit);
  const complete = inRange(airway, 0) && airway > 0 && inRange(fio2, 0.21, 1)
    && unit !== null && inRange(pao2, min, max);
  const calc = useCalculation("oxygenation_index", complete ? {
    mean_airway_pressure_cm_h2o: airway,
    fio2_fraction: fio2,
    pao2: { value: pao2, unit: unit.toLowerCase() },
  } : null);

  return (
    <CalculatorPage
      icon={IconLungs}
      title="Oxygenation index"
      badge="Neonatal"
      description="Use the ventilator readings at the time of arterial sampling. Leave the index blank if the ventilator does not report mean airway pressure."
      onReset={() => {
        setAirway(null);
        setFio2(null);
        setPao2(null);
        setUnit(null);
      }}
      calc={calc}
      incomplete={airway === 0
        ? "Mean airway pressure must be above zero."
        : "Enter all three measurements and select the arterial PaO₂ unit."}
      form={
        <>
          <NumberField
            label="Mean airway pressure"
            hint="Use the ventilator reading. Do not substitute mean arterial pressure or an estimate from settings."
            unit="cmH₂O"
            value={airway}
            onChange={setAirway}
            min={0}
          />
          <NumberField
            label="FiO₂ fraction"
            hint="Enter 0.50 for 50% oxygen."
            value={fio2}
            onChange={setFio2}
            min={0.21}
            max={1}
            step={0.01}
          />
          <ChoiceField
            label="Arterial PaO₂ unit"
            options={BLOOD_GAS_UNITS}
            layout="inline"
            value={unit}
            onChange={(next) => {
              if (unit !== null) setPao2(null);
              setUnit(next);
            }}
          />
          <NumberField
            label="Arterial PaO₂"
            hint="Use the oxygen partial pressure from the arterial blood gas."
            unit={unit ?? undefined}
            value={pao2}
            onChange={setPao2}
            min={unit ? min : undefined}
            max={unit ? max : undefined}
          />
        </>
      }
      result={(r) => {
        // Keep the engine's precision, including after kPa conversion, in a
        // narrow result column. The normal score size fits shorter values.
        const value = asText(r.result);
        return <ScoreTile value={value.length > 7
          ? <span style={{ display: "block", fontSize: "clamp(1.125rem, 4cqi, 1.5rem)" }}>{value}</span>
          : value} />;
      }}
      summary={(r) => summaryText({
        heading: `Oxygenation index: ${asText(r.result)}`,
        interpretation: r.interpretation,
        findingsTitle: "At arterial sampling",
        findings: [
          `Mean airway pressure ${airway} cmH₂O`,
          `FiO₂ ${fio2}`,
          `Arterial PaO₂ ${pao2} ${unit}`,
        ],
      })}
    />
  );
}

export const calculator: CalculatorModule = {
  name: "oxygenation_index",
  Component: OxygenationIndexCalculator,
  settings,
};
