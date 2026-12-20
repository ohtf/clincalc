// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

import { useEffect, useState } from "react";
import {
  Accordion,
  ActionIcon,
  Alert,
  Anchor,
  Badge,
  Button,
  Code,
  CopyButton,
  Group,
  ScrollArea,
  Stack,
  Tabs,
  Text,
  Textarea,
  Title,
  Tooltip,
} from "@mantine/core";
import {
  IconCheck,
  IconCopy,
  IconBrandGithub,
  IconPlayerPlay,
  IconTerminal2,
} from "@tabler/icons-react";

import {
  calculate,
  engineVersion,
  inputTemplate,
  runtime,
  type CalcSummary,
  type CalculationResponse,
} from "./api/calc";
import { useLocale } from "./locale";
import { caseHash, type ReviewCase } from "./reviewCases";
import { asText } from "./kit/format";
import type { FormResult } from "./kit/useCalculation";

const DOCS = "https://ohtf.github.io/clincalc";

interface Outcome {
  response: CalculationResponse | null;
  error: string | null;
}

function pretty(value: unknown): string {
  return JSON.stringify(value, null, 2);
}

function resultText(response: CalculationResponse): string {
  return `${asText(response.result)} ${asText(response.working.result_unit)}`.trim();
}

function shellQuote(text: string): string {
  return `'${text.replaceAll("'", `'\\''`)}'`;
}

// Quote individual strings, including keys. Replacing words in serialised
// JSON would also change strings containing "true", "false" or "null".
function pythonLiteral(value: unknown, indent = ""): string {
  if (value === null) return "None";
  if (typeof value === "boolean") return value ? "True" : "False";
  if (typeof value === "number" && !Number.isFinite(value)) {
    throw new RangeError("Number outside the supported range");
  }
  if (typeof value !== "object") return JSON.stringify(value);
  const next = indent + "    ";
  if (Array.isArray(value)) {
    return `[${value.map((item) => pythonLiteral(item, next)).join(", ")}]`;
  }
  const entries = Object.entries(value);
  if (!entries.length) return "{}";
  const lines = entries.map(([key, item]) =>
    `${next}${JSON.stringify(key)}: ${pythonLiteral(item, next)},`
  );
  return `{\n${lines.join("\n")}\n${indent}}`;
}

function snippets(name: string, requestText: string) {
  let compactInput: string;
  let python: string | null = null;
  try {
    const input = JSON.parse(requestText);
    compactInput = JSON.stringify(input);
    if (input !== null && typeof input === "object" && !Array.isArray(input)) {
      python = [
        "import clincalc",
        "",
        `inputs = ${pythonLiteral(input)}`,
        "",
        `result = clincalc.calculate(${JSON.stringify(name)}, inputs)`,
        'print(result["result"])',
      ].join("\n");
    }
  } catch {
    compactInput = requestText.replace(/\s+/g, " ").trim();
  }
  return {
    cli: `clincalc calc ${name} --input ${shellQuote(compactInput)}`,
    rest: [
      "clincalc api   # local REST API on 127.0.0.1:8080",
      `curl -s -X POST http://127.0.0.1:8080/calculators/${name} \\`,
      "  -H 'Content-Type: application/json' \\",
      `  -d ${shellQuote(compactInput)}`,
    ].join("\n"),
    python,
  };
}

function Snippet({ code }: { code: string }) {
  return (
    <Group align="flex-start" wrap="nowrap" gap="xs">
      <Code block style={{ flex: 1, whiteSpace: "pre-wrap", overflowWrap: "anywhere" }}>
        {code}
      </Code>
      <CopyButton value={code} timeout={1500}>
        {({ copied, copy }) => (
          <Tooltip label={copied ? "Copied" : "Copy"}>
            <ActionIcon aria-label={copied ? "Copied" : "Copy example"} variant="subtle" color={copied ? "teal" : "gray"} onClick={copy}>
              {copied ? <IconCheck size={16} /> : <IconCopy size={16} />}
            </ActionIcon>
          </Tooltip>
        )}
      </CopyButton>
    </Group>
  );
}

/**
 * The engine contract for every calculator: the exact JSON the engine
 * received and returned, editable and re-runnable, plus the same call from
 * the CLI, REST API, and Python. Edits detach the request from the form until
 * explicitly restored. Neither manual runs nor examples update the form.
 */
export function EnginePanel({ calc, crafted, example, fromForm }: {
  calc: CalcSummary;
  crafted: boolean;
  example?: ReviewCase;
  fromForm?: FormResult | null;
}) {
  const locale = useLocale();
  const [version, setVersion] = useState("");
  const [template, setTemplate] = useState("");
  const [draft, setDraft] = useState<string | null>(null);
  const [manual, setOutcome] = useState<Outcome | null>(null);
  const [running, setRunning] = useState(false);
  const edited = draft !== null;
  const following = !edited && !!fromForm;
  const requestText = draft ?? (example ? pretty(example.input) : fromForm ? pretty(fromForm.input) : template);
  const outcome = following ? fromForm : manual;
  const mode = edited ? "Independent JSON" : example ? "Synthetic case" : following ? "Following form" : "Template";
  // The Rust template wraps type hints in angle brackets, also inside nested objects.
  const placeholders = /:\s*"<[^"]+>/.test(requestText);
  const canRun = !running && !following && !placeholders && !!requestText.trim();

  useEffect(() => {
    engineVersion().then(setVersion).catch(() => setVersion(""));
  }, []);

  useEffect(() => {
    if (example) {
      let active = true;
      setRunning(true);
      calculate(calc.name, example.input)
        .then((response) => active && setOutcome({ response, error: null }))
        .catch((error: unknown) => active && setOutcome({ response: null, error: String(error) }))
        .finally(() => active && setRunning(false));
      return () => { active = false; };
    }
    let active = true;
    inputTemplate(calc.name)
      .then((template) => active && setTemplate(pretty(template)))
      .catch((e: unknown) => active && setTemplate(`// ${String(e)}`));
    return () => {
      active = false;
    };
  }, [calc.name, locale, example]);

  const code = snippets(calc.name, requestText);

  const run = async () => {
    if (!canRun) return;
    let input: unknown;
    try {
      input = JSON.parse(requestText);
    } catch (e) {
      setOutcome({ response: null, error: `Request is not valid JSON: ${String(e)}` });
      return;
    }
    if (typeof input !== "object" || input === null || Array.isArray(input)) {
      setOutcome({ response: null, error: "Request must be a JSON object." });
      return;
    }
    setRunning(true);
    try {
      const response = await calculate(calc.name, input as Record<string, unknown>);
      setOutcome({ response, error: null });
    } catch (e) {
      setOutcome({ response: null, error: String(e) });
    } finally {
      setRunning(false);
    }
  };

  const engineLine =
    runtime === "web"
      ? `clincalc ${version} · WebAssembly`
      : `clincalc ${version}, running natively`;

  const panel = (
    <Accordion
      className="engine-panel"
      variant="separated"
      radius="lg"
      defaultValue={runtime === "web" ? "engine" : null}
    >
      <Accordion.Item value="engine">
        <Accordion.Control icon={<IconTerminal2 size={20} />}>
          <Group gap="sm">
            <Text fw={700}>JSON input</Text>
            <Text size="sm" fw={600} aria-live="polite" c={edited ? "orange" : "teal"}>{mode}</Text>
            {version && (
              <Badge variant="light" color="gray">
                {engineLine}
              </Badge>
            )}
          </Group>
        </Accordion.Control>
        <Accordion.Panel>
          <Stack gap="md">
            <Text size="sm">
              {crafted && (edited
                ? "Run this JSON separately. Form edits won’t replace it. Copy form summary uses only the form. "
                : following
                  ? "The request and response match the form. Edit the JSON to try a separate calculation."
                  : "Complete the form to see its request and response, or edit the template here. ")}
              {example && "Edit the synthetic inputs and select Run to explore another result locally."}
              {placeholders && "Replace each quoted placeholder with a value, for example 40 in place of \"<number> …\"."}
            </Text>
            {edited && !example && (
              <Group>
                <Button size="sm" variant="default" disabled={running} onClick={() => {
                  setDraft(null);
                  setOutcome(null);
                }}>
                  {crafted ? "Restore from form" : "Restore template"}
                </Button>
                {crafted && !fromForm && <Text size="sm">The form is incomplete. Restoring shows the template.</Text>}
              </Group>
            )}

            <div className="engine-io">
              <Stack gap={6}>
                <Group justify="space-between">
                  <Text size="xs" tt="uppercase" fw={600} c="dimmed">
                    Request
                  </Text>
                  {!following && (
                    <Button
                      size="sm"
                      disabled={!canRun}
                      leftSection={<IconPlayerPlay size={14} />}
                      onClick={run}
                      loading={running}
                    >
                      Run
                    </Button>
                  )}
                </Group>
                <Textarea
                  aria-label="Request JSON"
                  autosize
                  minRows={6}
                  maxRows={18}
                  spellCheck={false}
                  value={requestText}
                  readOnly={running}
                  onChange={(e) => {
                    setDraft(e.currentTarget.value);
                    setOutcome(null);
                  }}
                  onKeyDown={(e) => {
                    if (!running && e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
                      e.preventDefault();
                      void run();
                    }
                  }}
                  styles={{ input: { fontFamily: "var(--mantine-font-family-monospace)" } }}
                />
                {canRun && <Text size="xs" c="dimmed">Ctrl+Enter or ⌘+Enter to run.</Text>}
              </Stack>

              <Stack gap={6}>
                <Text size="xs" tt="uppercase" fw={600} c="dimmed">
                  {following ? "Form response" : "JSON response"}
                </Text>
                {outcome?.error && (
                  <Alert color="red" variant="light" title="Check the request">
                    <Text size="sm" style={{ whiteSpace: "pre-wrap" }}>
                      {outcome.error}
                    </Text>
                  </Alert>
                )}
                {outcome?.response && (
                  <ScrollArea.Autosize mah={420}>
                    <Code block style={{ whiteSpace: "pre-wrap", wordBreak: "break-word" }}>
                      {pretty(outcome.response)}
                    </Code>
                  </ScrollArea.Autosize>
                )}
                {!outcome && (
                  <Text size="sm" c="dimmed">
                    {placeholders ? "Waiting for values." : running ? "Calculating…" : "Run the request to see the response."}
                  </Text>
                )}
              </Stack>
            </div>

            {!placeholders && <Tabs defaultValue="cli" variant="outline">
              <Tabs.List>
                <Tabs.Tab value="cli">Command line</Tabs.Tab>
                <Tabs.Tab value="rest">REST API</Tabs.Tab>
                <Tabs.Tab value="python">Python</Tabs.Tab>
              </Tabs.List>
              <Tabs.Panel value="cli" pt="sm">
                <Snippet code={code.cli} />
              </Tabs.Panel>
              <Tabs.Panel value="rest" pt="sm">
                <Snippet code={code.rest} />
              </Tabs.Panel>
              <Tabs.Panel value="python" pt="sm">
                {code.python ? <Snippet code={code.python} /> : (
                  <Text size="sm">Enter a valid JSON object with finite numbers to see the Python example.</Text>
                )}
              </Tabs.Panel>
            </Tabs>}

            <Text size="xs" c="dimmed">
              <Anchor href={`${DOCS}/install/`} target="_blank" rel="noreferrer">
                Install clincalc
              </Anchor>
              {" · "}
              <Anchor href={`${DOCS}/cli-reference/`} target="_blank" rel="noreferrer">
                CLI reference
              </Anchor>
              {" · "}
              <Anchor href={`${DOCS}/mcp/`} target="_blank" rel="noreferrer">
                MCP server
              </Anchor>
              {" · "}
              <Anchor href={`${DOCS}/python/`} target="_blank" rel="noreferrer" style={{ whiteSpace: "nowrap" }}>
                Python package
              </Anchor>
            </Text>
          </Stack>
        </Accordion.Panel>
      </Accordion.Item>
    </Accordion>
  );

  if (!example) return (
    <Stack>
      {panel}
      {runtime === "web" && <ReportProblem calc={calc} version={version} />}
    </Stack>
  );
  const result = outcome?.response;
  return (
    <Stack gap="lg">
      <Stack gap="xs" maw="58ch">
        <Title order={1} size="h2">{calc.title}</Title>
        {edited ? (
          <Text>
            Edited locally.{" "}
            <Anchor component="button" onClick={() => window.location.reload()}>
              Restore the synthetic case
            </Anchor>
          </Text>
        ) : (
          <Text><strong>Synthetic case:</strong> {example.scenario}</Text>
        )}
        <Stack gap={4} role="status" style={{ overflowWrap: "anywhere" }}>
          {running ? "Calculating…" : result ? (
            <>
              <Text fw={700} size="xl">Result: {resultText(result)}</Text>
              <Text size="sm">{result.interpretation}</Text>
            </>
          ) : outcome?.error ?? "Select Run to calculate."}
        </Stack>
        {!running && outcome && (
          <ReportProblem calc={calc} version={version}
            original={edited ? undefined : { example, response: result }} />
        )}
      </Stack>
      {panel}
    </Stack>
  );
}

/** The only reportable values are from the bundled case's original WASM run. */
function ReportProblem({ calc, version, original }: {
  calc: CalcSummary;
  version: string;
  original?: { example: ReviewCase; response?: CalculationResponse | null };
}) {
  const url = new URL("https://github.com/ohtf/clincalc/issues/new");
  const response = original?.response;
  const result = response ? resultText(response) : "No result returned";
  url.searchParams.set("title", original ? `${calc.title}: ${original.example.id}` : `${calc.title}: `);
  url.searchParams.set("body", [
    "<!-- NEVER INCLUDE PATIENT INFORMATION -->",
    "",
    original ? `Case: ${DOCS}/try/${caseHash(original.example)}` : `Calculator: ${DOCS}/try/#${calc.name}`,
    `Engine: ${version || "unknown"} (WASM), build: ${import.meta.env.VITE_BUILD_SHA || "local"}`,
    original ? `Result: ${result}` : "Describe how to reproduce this with invented inputs and what you saw:",
    "",
    "### What looks wrong?",
    "",
    "### What should you have seen? Include the expected answer and units.",
    "",
    "### Source or working (if known)",
    "",
    "### Optional screenshot (crop to the synthetic result only)",
    "",
  ].join("\n"));
  return (
    <Stack gap={6} align="flex-start">
      <Button component="a" variant="default" leftSection={<IconBrandGithub size={16} />}
        href={url.href} target="_blank" rel="noreferrer">
        Report a problem
      </Button>
      <Text size="sm">
        {original
          ? "Opens a GitHub draft with the synthetic case link, build and result."
          : "Opens a GitHub draft with just the calculator link and build. Your inputs and results stay here."}
        {" "}Issues are public. Never include patient information.
      </Text>
    </Stack>
  );
}
