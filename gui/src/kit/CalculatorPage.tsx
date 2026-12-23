// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

import { createContext, useContext, useEffect, useLayoutEffect, useRef, useState, type ComponentType, type ReactNode } from "react";
import {
  ActionIcon,
  Alert,
  Badge,
  Box,
  Button,
  Card,
  Checkbox,
  Divider,
  Group,
  Loader,
  Modal,
  Paper,
  Stack,
  Text,
  Textarea,
  ThemeIcon,
  Title,
  Tooltip,
} from "@mantine/core";
import { notifications } from "@mantine/notifications";
import { IconAlertCircle, IconCheck, IconCopy, IconRefresh } from "@tabler/icons-react";

import { engineVersion, runtime, webBuild, type CalculationResponse } from "../api/calc";
import { NumericErrors, type Calculation } from "./useCalculation";
import { useBookmarkControls } from "./settings";

export const EditedSummary = createContext<((edited: boolean) => void) | null>(null);

// Incomplete forms have no engine request. Compare the controls themselves
// on Reset, including invalid text and values set by actions such as Today.
function fieldValues(container: HTMLElement) {
  const fields = container.querySelectorAll<HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement>(
    "input, select, textarea",
  );
  return JSON.stringify(Array.from(fields, (field) =>
    field instanceof HTMLInputElement && (field.type === "radio" || field.type === "checkbox")
      ? field.checked : field.value,
  ));
}

export interface CalculatorPageProps {
  icon: ComponentType<{ size?: number | string }>;
  title: string;
  /** Short clinical context, e.g. "Acute sore throat". */
  badge?: string;
  /** One or two sentences: what it estimates, for whom, and the source. */
  description: ReactNode;
  onReset: () => void;
  /** Heading above the form, e.g. "Tick each criterion that applies". */
  formTitle?: string;
  form: ReactNode;
  calc: Calculation;
  /** Shown instead of a result while `calc.input` is null. */
  incomplete?: string;
  incompleteAction?: ReactNode;
  /** The headline: usually a ScoreTile plus a band badge. */
  result: (response: CalculationResponse) => ReactNode;
  /** Optional detail under the interpretation, e.g. Facts. */
  details?: (response: CalculationResponse) => ReactNode;
  /** The paste-ready text; see `summaryText`. */
  summary: (response: CalculationResponse) => string;
  maw?: number;
}

/**
 * The page every hand-crafted calculator shares: header, form card, live
 * result card, and the editable paste-ready summary (the "soft
 * interoperability" headline). Calculators supply only what is specific to
 * them - their fields, their headline, and their summary wording.
 */
export function CalculatorPage({
  icon: Icon,
  title,
  badge,
  description,
  onReset,
  formTitle,
  form,
  calc,
  incomplete = "Complete the form to calculate.",
  incompleteAction,
  result,
  details,
  summary,
  maw = 960,
}: CalculatorPageProps) {
  const { response, error, pending, input } = calc;
  const bookmark = useBookmarkControls();
  const invalid = useContext(NumericErrors)?.invalid;
  const setEdited = useContext(EditedSummary);
  const [resetCount, setResetCount] = useState(0);
  const fields = useRef<HTMLDivElement>(null);
  const initialValues = useRef("");
  const resultCard = useRef<HTMLDivElement>(null);
  const [version, setVersion] = useState("");
  const [draft, setDraft] = useState<{ source: CalculationResponse; text: string } | null>(null);
  const [confirmReset, setConfirmReset] = useState(false);
  const outdated = draft !== null && draft.source !== response;
  const build = runtime === "web" ? `\nWeb build: ${webBuild}` : "";
  const generated = response
    ? `${summary(response)}\n\nReference: ${response.reference}\nclincalc ${version} (${response.calculator})${build}`
    : "";
  const clipboardText = draft && !outdated ? draft.text : generated;
  const edited = draft !== null;
  const notice = response?.working.disclaimer;
  // ClinRisk includes its full notice at the end of the engine interpretation.
  // Separate it visually while leaving the JSON and clipboard text intact.
  const separateNotice = typeof notice === "string" && !!notice && response?.interpretation.endsWith(notice);

  useLayoutEffect(() => {
    if (fields.current) initialValues.current = fieldValues(fields.current);
  }, [resetCount]);

  useLayoutEffect(() => {
    setEdited?.(edited);
    return () => setEdited?.(false);
  }, [edited, setEdited]);

  useEffect(() => {
    engineVersion().then(setVersion).catch(() => setVersion("(version unavailable)"));
  }, []);

  function reset() {
    calc.review?.setChecked(false);
    setConfirmReset(false);
    setDraft(null);
    setResetCount((n) => n + 1);
    onReset();
  }

  function requestReset() {
    if (draft || (fields.current && fieldValues(fields.current) !== initialValues.current)) {
      setConfirmReset(true);
    } else {
      reset();
    }
  }

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(clipboardText);
      notifications.show({
        title: "Copied",
        message: `${title} form summary copied.`,
        color: "teal",
        icon: <IconCheck size={18} />,
        autoClose: 2000,
      });
    } catch {
      notifications.show({
        title: "Copy failed",
        message: "Select the text above and copy manually.",
        color: "red",
        icon: <IconAlertCircle size={18} />,
      });
    }
  };

  return (
    <Stack gap="lg" maw={maw}>
      <Modal opened={confirmReset} onClose={() => setConfirmReset(false)} title="Reset the form?">
        <Stack>
          <Text>
            Resetting clears your entries{bookmark?.linked && " and removes settings from the URL"}.
            {draft && " It also discards your edited summary."} You can’t undo this.
          </Text>
          <Group justify="flex-end">
            <Button data-autofocus variant="default" onClick={() => setConfirmReset(false)}>Cancel</Button>
            <Button onClick={reset}>Reset and discard edits</Button>
          </Group>
        </Stack>
      </Modal>
      <Group justify="space-between" align="flex-start" wrap="nowrap">
        <Box>
          <Group gap="sm" mb={4}>
            <ThemeIcon size="lg" variant="light" color="teal" radius="md">
              <Icon size={22} />
            </ThemeIcon>
            <Title order={1} size="h2">{title}</Title>
            {badge && (
              <Badge color="teal" variant="light">
                {badge}
              </Badge>
            )}
          </Group>
          <Text c="dimmed" size="sm" maw="60ch">
            {description}
          </Text>
        </Box>
        <Tooltip label="Reset the form">
          <ActionIcon variant="subtle" color="gray" onClick={requestReset} size="lg" aria-label="Reset the form">
            <IconRefresh size={18} />
          </ActionIcon>
        </Tooltip>
      </Group>

      {bookmark?.linked && bookmark.controls}
      <Button className="jump-result" variant="default" onClick={() => {
        resultCard.current?.focus({ preventScroll: true });
        resultCard.current?.scrollIntoView({ block: "start" });
      }}>Jump to result</Button>
      <Group className="calc-columns" align="stretch" gap="lg" wrap="nowrap">
        <Card withBorder padding="lg" radius="lg" style={{ flex: 1 }}>
          <Stack gap="md" key={resetCount} ref={fields}>
            {formTitle && (
              <>
                <Text fw={600}>{formTitle}</Text>
                <Divider />
              </>
            )}
            {form}
            {calc.review && (
              <Checkbox
                size="md"
                label={calc.review.label}
                checked={calc.review.checked}
                onChange={(event) => calc.review?.setChecked(event.currentTarget.checked)}
              />
            )}
            {!bookmark?.linked && bookmark?.controls}
          </Stack>
        </Card>

        <Card
          ref={resultCard}
          tabIndex={-1}
          role="region"
          aria-label="Form result"
          withBorder
          padding="lg"
          radius="lg"
          style={{ flex: 1 }}
          bg="var(--mantine-color-default-hover)"
          data-result-state={
            input === null ? "incomplete" : error ? "error" : response ? "ready" : "pending"
          }
        >
          <Stack gap="md">
            <Text fw={600} c="dimmed" size="sm" tt="uppercase">
              Form result
            </Text>
            <Box aria-live="polite" aria-atomic="true" aria-label={`${title} result`}>
              {input === null && (
                <Text c="dimmed" size="sm">
                  {invalid ? "Check the highlighted values before calculating."
                    : calc.review ? "Review the entries and tick the confirmation to calculate." : incomplete}
                </Text>
              )}
              {response && !error && result(response)}
            </Box>
            {input === null && incompleteAction}
            {input !== null && pending && !response && !error && (
              <Group gap="xs">
                <Loader size="xs" />
                <Text c="dimmed">Computing…</Text>
              </Group>
            )}
            {input !== null && error && (
              <Alert color="red" variant="light" title="The engine could not score this input">
                <Text size="sm" style={{ whiteSpace: "pre-wrap" }}>
                  {error}
                </Text>
              </Alert>
            )}
            {input !== null && response && !error && (
              <>
                <Text size="sm" style={{ lineHeight: 1.55 }}>
                  {separateNotice ? response.interpretation.slice(0, -notice.length).trimEnd() : response.interpretation}
                </Text>
                {details && (
                  <>
                    <Divider my={4} />
                    {details(response)}
                  </>
                )}
              </>
            )}
          </Stack>
        </Card>
      </Group>

      {separateNotice && (
        <Alert role="note" color="yellow" title={`${title} licence notice`}>
          <Text size="xs">{notice}</Text>
        </Alert>
      )}
      {outdated && (
        <Alert color="orange" title="Previous draft - outdated">
          <Stack gap="xs">
            <Text size="sm">The form changed. Compare your edits with the new summary before discarding this draft.</Text>
            <Textarea aria-label="Outdated draft" readOnly autosize maxRows={8} value={draft.text} />
            <Group>
              <Button variant="default" onClick={() => setDraft(null)}>Discard previous draft</Button>
            </Group>
          </Stack>
        </Alert>
      )}
      {input !== null && response && !error && version && (
        <Paper
          withBorder
          radius="lg"
          p="lg"
          className="clipboard-preview"
          style={{ borderColor: "var(--mantine-color-teal-4)", borderWidth: 2 }}
        >
          <Stack gap="sm">
            <Group justify="space-between" align="center">
              <Box>
                <Text fw={700} size="md">
                  Paste-ready summary
                </Text>
                <Text size="xs" c="dimmed">
                  {outdated ? "Review the current summary below. Discard the previous draft to edit or copy."
                    : draft ? "Edited for this calculation. Leaving this page clears your edits."
                    : "Edit before copying. Changing the form creates a new summary."}
                </Text>
              </Box>
              <Button leftSection={<IconCopy size={16} />} color="teal" onClick={copy}
                disabled={outdated || !clipboardText.trim()}>
                Copy form summary
              </Button>
            </Group>
            <Textarea
              aria-label="Paste-ready summary"
              autosize
              minRows={6}
              maxRows={14}
              value={clipboardText}
              readOnly={outdated}
              onChange={(e) => {
                const text = e.currentTarget.value;
                setDraft(text === generated ? null : { source: response, text });
              }}
              styles={{ input: { background: "var(--mantine-color-body)" } }}
            />
            {draft && !outdated && <Group><Button variant="default" onClick={() => setDraft(null)}>
              Restore generated summary
            </Button></Group>}
          </Stack>
        </Paper>
      )}
    </Stack>
  );
}
