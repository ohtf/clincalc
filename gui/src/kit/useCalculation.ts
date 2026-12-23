// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

import { createContext, useContext, useLayoutEffect, useState } from "react";

import { calculate, type CalculationResponse } from "../api/calc";

export interface Calculation {
  /** The input last sent, or null while the form is incomplete. */
  input: Record<string, unknown> | null;
  response: CalculationResponse | null;
  error: string | null;
  pending: boolean;
  review?: { label: string; checked: boolean; setChecked: (value: boolean) => void };
}

export interface FormResult {
  input: Record<string, unknown>;
  response: CalculationResponse | null;
  error: string | null;
}

/** Only the active form can publish to its adjacent JSON panel. */
export const FormResultContext = createContext<((result: FormResult | null) => void) | null>(null);

// An invalid optional measurement must never look like an omitted one.
export const NumericErrors = createContext<{
  invalid: boolean;
  report: (id: string, invalid: boolean) => void;
} | null>(null);

/** An untouched checklist must not assert clinical negatives (H004).
 * Confirmation belongs only to this exact set of findings, never to JSON experiments. */
export function useReviewedCalculation(
  name: string,
  input: Record<string, unknown> | null,
  label = "I have reviewed all criteria. Unticked findings are absent.",
): Calculation {
  // Invalid text in an optional number field and a blank both produce null.
  // A previous confirmation of the blank must not survive the invalid edit.
  const invalid = useContext(NumericErrors)?.invalid;
  const key = input === null || invalid ? null : JSON.stringify(input);
  const [reviewed, setReviewed] = useState<string | null>(null);
  const checked = key !== null && reviewed === key;
  const calc = useCalculation(name, checked ? input : null);
  useLayoutEffect(() => {
    if (!checked) setReviewed(null);
  }, [checked]);
  if (key === null) return calc;
  return {
    ...calc,
    review: { label, checked, setChecked: (value) => setReviewed(value ? key : null) },
  };
}

/**
 * Recompute on every change. `input` is null until the form is complete; the
 * engine is never called with a partial or out-of-range input, and a result
 * never outlives the input that produced it.
 */
export function useCalculation(
  name: string,
  input: Record<string, unknown> | null,
): Calculation {
  const errors = useContext(NumericErrors);
  if (errors?.invalid) input = null;
  const key = input === null ? null : JSON.stringify(input);
  const publish = useContext(FormResultContext);
  const [completed, setCompleted] = useState<{ key: string; result: FormResult } | null>(null);

  useLayoutEffect(() => {
    // Remove the previous response before the next request can paint.
    publish?.(null);
    if (key === null) {
      setCompleted(null);
      return;
    }
    let cancelled = false;
    const request = JSON.parse(key) as Record<string, unknown>;
    function finish(result: FormResult) {
      if (cancelled || key === null) return;
      setCompleted({ key, result });
      publish?.(result);
    }
    calculate(name, request).then(
      (response) => finish({ input: request, response, error: null }),
      (error: unknown) => finish({ input: request, response: null, error: String(error) }),
    );
    return () => {
      cancelled = true;
    };
  }, [name, key, publish]);

  return completed?.key === key
    ? { ...completed.result, pending: false }
    : { input, response: null, error: null, pending: key !== null };
}
