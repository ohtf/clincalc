// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

import { useContext, useId, useLayoutEffect, useState, type ReactNode } from "react";
import {
  Checkbox,
  Group,
  TextInput,
  Radio,
  SegmentedControl,
  Stack,
  Text,
  VisuallyHidden,
} from "@mantine/core";
import { NumericErrors } from "./useCalculation";

/** A yes/no criterion. Unticked means "absent", so only use it where the
 * source treats absence as the default. */
export function YesNoField({
  label,
  hint,
  checked,
  onChange,
}: {
  label: ReactNode;
  hint?: ReactNode;
  checked: boolean;
  onChange: (checked: boolean) => void;
}) {
  return (
    <Checkbox
      size="md"
      label={label}
      description={hint}
      checked={checked}
      // Read `.checked` synchronously: React may run a functional state
      // updater after the synthetic event's currentTarget is cleared.
      onChange={(e) => onChange(e.currentTarget.checked)}
    />
  );
}

export interface Choice<T extends string> {
  value: T;
  label: string;
  hint?: string;
}

/** QRISK3 and QFracture use two indicators with a common no-diabetes baseline. */
export type DiabetesStatus = "none" | "type1" | "type2";
export const DIABETES: Choice<DiabetesStatus>[] = [
  { value: "none", label: "None" },
  { value: "type1", label: "Type 1" },
  { value: "type2", label: "Type 2" },
];

/**
 * One of a fixed set of options. `radio` (default) stacks options with long
 * labels, points, or hints; `inline` lays two to four short options (units,
 * Yes/No, Positive/Negative) in a row; `segmented` is a compact toggle.
 */
export function ChoiceField<T extends string>({
  label,
  hint,
  value,
  onChange,
  options,
  layout = "radio",
}: {
  label: ReactNode;
  hint?: ReactNode;
  value: T | null;
  onChange: (value: T) => void;
  options: Choice<T>[];
  layout?: "radio" | "inline" | "segmented";
}) {
  const labelId = useId();
  if (layout === "inline") {
    return (
      <Radio.Group label={label} description={hint} value={value} onChange={(v) => onChange(v as T)}>
        <Group gap="lg" mt={8}>
          {options.map((o) => (
            <Radio key={o.value} value={o.value} label={o.label} />
          ))}
        </Group>
      </Radio.Group>
    );
  }
  if (layout === "segmented") {
    return (
      <Stack gap={4}>
        <Text id={labelId} size="sm" fw={500}>
          {label}
        </Text>
        {hint && (
          <Text size="xs" c="dimmed">
            {hint}
          </Text>
        )}
        <SegmentedControl
          aria-labelledby={labelId}
          fullWidth
          value={value ?? ""}
          onChange={(v) => onChange(v as T)}
          data={options.map((o) => ({ value: o.value, label: o.label }))}
        />
      </Stack>
    );
  }
  return (
    <Radio.Group label={label} description={hint} value={value} onChange={(v) => onChange(v as T)}>
      <Stack gap={8} mt={8}>
        {options.map((o) => (
          <Radio key={o.value} value={o.value} label={o.label} description={o.hint} />
        ))}
      </Stack>
    </Radio.Group>
  );
}

/** True when `value` is a finite number within [min, max] (bounds optional). */
export function inRange(value: number | null, min?: number, max?: number): value is number {
  return (
    value !== null &&
    Number.isFinite(value) &&
    (min === undefined || value >= min) &&
    (max === undefined || value <= max)
  );
}

// Validate the entire string before conversion. A numeric formatter can turn
// "<10" into "10", "-4" into "4" or "1e2" into "12" before onChange runs.
function numberError(text: string, decimals?: number) {
  if (!text) return;
  if (text.length > 64) return "This entry is too long. Enter one measurement.";
  if (!/^-?(?:\d+|\d*\.\d+)$/.test(text)) {
    return "Enter one exact number. Use a decimal point, without units, commas or qualifiers.";
  }
  const fraction = text.split(".")[1] ?? "";
  if (decimals !== undefined && fraction.length > decimals) {
    return decimals === 0 ? "Enter a whole number." : `Use at most ${decimals} decimal place${decimals === 1 ? "" : "s"}.`;
  }
  if (text.replace(/[-.]/g, "").replace(/^0+|0+$/g, "").length > 15 ||
      Math.abs(Number(text)) > Number.MAX_SAFE_INTEGER || fraction.length > 15) {
    return "This number is too large or too precise to use safely.";
  }
}

/** Keep the original entry visible for correction, including invalid pastes. */
export function NumberField({
  id,
  label,
  hint,
  unit,
  value,
  onChange,
  min,
  max,
  step,
  decimals,
  positive,
}: {
  id?: string;
  label: ReactNode;
  hint?: ReactNode;
  unit?: string;
  value: number | null;
  onChange: (value: number | null) => void;
  min?: number;
  max?: number;
  step?: number;
  decimals?: number;
  positive?: boolean;
}) {
  const fieldId = useId();
  const report = useContext(NumericErrors)?.report;
  const [entry, setEntry] = useState({ text: String(value ?? ""), value, unit });
  // Parent resets, dependent field clearing and changes of unit supersede local text.
  if (entry.value !== value || entry.unit !== unit) {
    setEntry({ text: String(value ?? ""), value, unit });
  }
  function rangeError(n: number | null) {
    if (n === null) return;
    if (positive && n <= 0) return "Enter a value greater than zero.";
    if (inRange(n, min, max)) return;
    const range = min !== undefined && max !== undefined
      ? `${min}–${max}` : min !== undefined ? `at least ${min}` : `at most ${max}`;
    return `Expected ${range}${unit ? ` ${unit}` : ""}`;
  }

  const error = numberError(entry.text, decimals) ?? rangeError(value);
  useLayoutEffect(() => {
    if (!error) return;
    report?.(fieldId, true);
    return () => report?.(fieldId, false);
  }, [fieldId, report, error]);

  function change(text: string) {
    const invalid = numberError(text, decimals);
    const next = !text || invalid ? null : Number(text);
    // Block even an optional input in the same event as the form update.
    report?.(fieldId, !!invalid || !!rangeError(next));
    setEntry({ text, value: next, unit });
    onChange(next);
  }

  return (
    <TextInput
      id={id}
      inputMode={decimals === 0 ? "numeric" : "decimal"}
      autoComplete="off"
      label={<>{label}{unit && <Text span aria-hidden c="dimmed" size="sm"> {unit}</Text>}</>}
      description={unit ? <><VisuallyHidden>Unit: {unit}. </VisuallyHidden>{hint}</> : hint}
      value={entry.text}
      onChange={(event) => change(event.currentTarget.value)}
      onPaste={(event) => {
        const pasted = event.clipboardData.getData("text");
        // Single-line inputs strip newlines and could join two measurements.
        if (/[\r\n]/.test(pasted)) {
          event.preventDefault();
          change(pasted.replace(/[\r\n]+/g, " "));
        }
      }}
      onKeyDown={(event) => {
        if (event.key !== "ArrowUp" && event.key !== "ArrowDown") return;
        if (value === null || error) return;
        event.preventDefault();
        const increment = step ?? 1;
        const next = value + (event.key === "ArrowUp" ? increment : -increment);
        change(String(Number(next.toPrecision(15))));
      }}
      error={error}
      data-min={min}
      data-max={max}
    />
  );
}
