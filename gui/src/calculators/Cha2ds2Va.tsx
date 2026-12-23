// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

import { useState } from "react";
import { Divider } from "@mantine/core";
import { IconBrain } from "@tabler/icons-react";

import {
  CalculatorPage,
  inRange,
  NumberField,
  ScoreTile,
  YesNoField,
  fmt,
  summaryText,
  useReviewedCalculation,
  type CalculatorModule,
} from "../kit";

/** CHA2DS2-VA stroke risk in atrial fibrillation (2024 ESC AF Guidelines, Van Gelder 2024). */

const CRITERIA = [
  {
    key: "congestive_heart_failure",
    label: "Chronic heart failure (+1)",
    summary: "Heart failure symptoms and signs or LVEF of 40% or less",
    hint: "Symptoms and signs of heart failure at any LVEF, or asymptomatic LVEF of 40% or less.",
  },
  {
    key: "hypertension",
    label: "Hypertension (+1)",
    summary: "Hypertension criterion met",
    hint: "Current antihypertensive treatment or resting BP above 140/90 mmHg on at least two occasions.",
  },
  {
    key: "diabetes",
    label: "Diabetes mellitus (+1)",
    summary: "Diabetes or glucose-lowering therapy",
    hint: "Type 1 or type 2 diabetes, or glucose-lowering therapy. Verify the treatment indication.",
  },
  {
    key: "stroke_tia_thromboembolism",
    label: "Prior stroke, TIA, or arterial thromboembolism (+2)",
    summary: "Prior stroke, TIA, or arterial thromboembolism",
    hint: "Includes transient ischaemic attack. Excludes venous thromboembolism.",
  },
  {
    key: "vascular_disease",
    label: "Vascular disease (+1)",
    summary: "Vascular disease",
    hint: "Coronary or peripheral vascular disease (ESC 2024 Table 10). Includes angina, prior coronary revascularisation, significant coronary disease on imaging and complex aortic plaque.",
  },
] as const;

type Key = (typeof CRITERIA)[number]["key"];
type Criteria = Record<Key, boolean>;

const AGE = { min: 18, max: 120 };
const noneTicked = (): Criteria =>
  Object.fromEntries(CRITERIA.map((c) => [c.key, false])) as Criteria;

function Cha2ds2VaCalculator() {
  const [criteria, setCriteria] = useState<Criteria>(noneTicked);
  const [age, setAge] = useState<number | null>(null);

  const complete = inRange(age, AGE.min, AGE.max) && Number.isInteger(age);
  const calc = useReviewedCalculation("cha2ds2_va", complete ? { age, ...criteria } : null);

  return (
    <CalculatorPage
      icon={IconBrain}
      title="CHA₂DS₂-VA"
      badge="Atrial fibrillation"
      description="Stroke risk in clinical atrial fibrillation (ESC 2024). Sex adds no points. Female sex remains an age-dependent stroke risk modifier."
      onReset={() => {
        setCriteria(noneTicked());
        setAge(null);
      }}
      formTitle="Tick each criterion that applies"
      calc={calc}
      incomplete="Enter the patient's age to calculate."
      form={
        <>
          {CRITERIA.map((c) => (
            <YesNoField
              key={c.key}
              label={c.label}
              hint={c.hint}
              checked={criteria[c.key]}
              onChange={(checked) => setCriteria((prev) => ({ ...prev, [c.key]: checked }))}
            />
          ))}
          <Divider />
          <NumberField
            label="Age"
            hint="65-74 scores 1, 75 or over scores 2."
            unit="years"
            value={age}
            onChange={setAge}
            min={AGE.min}
            max={AGE.max}
            decimals={0}
          />
        </>
      }
      result={(r) => <ScoreTile value={fmt(r.result)} outOf={8} />}
      summary={(r) =>
        summaryText({
          heading: `CHA₂DS₂-VA score ${fmt(r.result)} / 8`,
          interpretation: r.interpretation,
          findingsTitle: "Criteria present",
          findings: [
            ...CRITERIA.filter((c) => criteria[c.key]).map((c) => c.summary),
            `Age ${age} years`,
          ],
        })
      }
    />
  );
}

export const calculator: CalculatorModule = { name: "cha2ds2_va", Component: Cha2ds2VaCalculator };
