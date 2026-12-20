// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

import { useState } from "react";
import { SimpleGrid } from "@mantine/core";
import { IconFlask } from "@tabler/icons-react";

import {
  CalculatorPage,
  Facts,
  NumberField,
  ScoreTile,
  fmt,
  summaryText,
  useCalculation,
  useSetting,
  type CalculatorModule,
  type Choice,
  ChoiceField,
} from "../kit";

/** UKELD, the UK liver-transplant listing score (Barber 2011). */

/** Both laboratory units default to µmol/L even without a saved preference. */
type Unit = "umol/L" | "mg/dL";

const UNITS: Choice<Unit>[] = [
  { value: "umol/L", label: "µmol/L" },
  { value: "mg/dL", label: "mg/dL" },
];

const positive = (v: number | null): v is number => v !== null && Number.isFinite(v) && v > 0;
const unitText = (u: Unit) => (u === "umol/L" ? "µmol/L" : u);

const settings = { creatinine_unit: UNITS, bilirubin_unit: UNITS };

function UkeldCalculator() {
  const [inr, setInr] = useState<number | null>(null);
  const [creatinine, setCreatinine] = useState<number | null>(null);
  const [creatinineChoice, setCreatinineUnit] = useSetting(settings, "creatinine_unit", setCreatinine);
  const creatinineUnit = creatinineChoice ?? "umol/L";
  const [bilirubin, setBilirubin] = useState<number | null>(null);
  const [bilirubinChoice, setBilirubinUnit] = useSetting(settings, "bilirubin_unit", setBilirubin);
  const bilirubinUnit = bilirubinChoice ?? "umol/L";
  const [sodium, setSodium] = useState<number | null>(null);

  const complete = positive(inr) && positive(creatinine) && positive(bilirubin) && positive(sodium);
  const calc = useCalculation(
    "ukeld",
    complete
      ? {
          inr,
          creatinine,
          creatinine_unit: creatinineUnit,
          bilirubin,
          bilirubin_unit: bilirubinUnit,
          sodium,
        }
      : null,
  );

  return (
    <CalculatorPage
      icon={IconFlask}
      title="UKELD"
      badge="UK liver transplant listing"
      description="UK Model for End-Stage Liver Disease from INR, creatinine, bilirubin, and sodium (Barber 2011). A score of 49 or more is the UK minimum for the elective adult liver-transplant list."
      onReset={() => {
        setInr(null);
        setCreatinine(null);
        setCreatinineUnit(null);
        setBilirubin(null);
        setBilirubinUnit(null);
        setSodium(null);
      }}
      calc={calc}
      incomplete="Enter INR, creatinine, bilirubin, and sodium to calculate."
      form={
        <SimpleGrid cols={2} spacing="md">
          <NumberField
            label="Creatinine"
            unit={unitText(creatinineUnit)}
            value={creatinine}
            onChange={setCreatinine}
            positive
            min={0}
            decimals={1}
          />
          <ChoiceField layout="inline"
            label="Creatinine unit"
            hint="UKELD is defined in µmol/L, as UK laboratories report it. 1 mg/dL = 88.4 µmol/L."
            value={creatinineUnit}
            onChange={(next) => {
              if (!creatinineChoice && next !== creatinineUnit) setCreatinine(null);
              setCreatinineUnit(next);
            }}
            options={UNITS}
          />
          <NumberField
            label="Total bilirubin"
            unit={unitText(bilirubinUnit)}
            value={bilirubin}
            onChange={setBilirubin}
            positive
            min={0}
            decimals={1}
          />
          <ChoiceField layout="inline"
            label="Bilirubin unit"
            hint="UKELD is defined in µmol/L. 1 mg/dL = 17.1 µmol/L."
            value={bilirubinUnit}
            onChange={(next) => {
              if (!bilirubinChoice && next !== bilirubinUnit) setBilirubin(null);
              setBilirubinUnit(next);
            }}
            options={UNITS}
          />
          <NumberField
            label="Sodium"
            unit="mmol/L"
            value={sodium}
            onChange={setSodium}
            positive
            min={0}
            decimals={1}
          />
          <NumberField label="INR" value={inr} onChange={setInr} positive min={0} decimals={2} />
        </SimpleGrid>
      }
      result={(r) => (
        <ScoreTile
          value={fmt(r.result)}
          badge={
            r.working.meets_listing_threshold === true
              ? `meets listing threshold (${fmt(r.working.listing_threshold)})`
              : `below listing threshold (${fmt(r.working.listing_threshold)})`
          }
        />
      )}
      details={(r) => (
        <Facts
          title="Values used in the formula"
          items={[
            ["Creatinine", `${fmt(r.working.creatinine_umol_used)} µmol/L`],
            ["Bilirubin", `${fmt(r.working.bilirubin_umol_used)} µmol/L`],
            ["Sodium", `${fmt(r.working.sodium_mmol)} mmol/L`],
            ["INR", fmt(r.working.inr, 2)],
            ["Unrounded score", fmt(r.working.raw_score, 2)],
          ]}
        />
      )}
      summary={(r) =>
        summaryText({
          heading: `UKELD score ${fmt(r.result)} (${
            r.working.meets_listing_threshold === true ? "meets" : "does not meet"
          } the listing threshold of ${fmt(r.working.listing_threshold)})`,
          interpretation: r.interpretation,
          findingsTitle: "Results",
          findings: [
            `INR ${inr}`,
            `Creatinine ${creatinine} ${unitText(creatinineUnit)}`,
            `Bilirubin ${bilirubin} ${unitText(bilirubinUnit)}`,
            `Sodium ${sodium} mmol/L`,
          ],
        })
      }
    />
  );
}

export const calculator: CalculatorModule = { name: "ukeld", Component: UkeldCalculator, settings };
