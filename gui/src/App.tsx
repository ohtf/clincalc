// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type KeyboardEvent,
  type PointerEvent as ReactPointerEvent,
} from "react";
import {
  ActionIcon,
  Anchor,
  AppShell,
  Badge,
  Box,
  Burger,
  Button,
  Center,
  Group,
  Loader,
  Modal,
  NavLink,
  Select,
  Stack,
  Text,
  TextInput,
  Title,
  useComputedColorScheme,
  useMantineColorScheme,
} from "@mantine/core";
import { useFocusTrap, useMediaQuery } from "@mantine/hooks";
import {
  IconAlertTriangle,
  IconBook,
  IconBrandGithub,
  IconLanguage,
  IconMoon,
  IconSearch,
  IconSun,
} from "@tabler/icons-react";

import logoUrl from "/logo.svg";
import {
  calculate,
  compiledLocales,
  listCalculators,
  runtime,
  type CalculationResponse,
  type CalcSummary,
} from "./api/calc";
import { EnginePanel } from "./EnginePanel";
import { caseHash, reviewCases } from "./reviewCases";
import { asText, type CalculatorModule } from "./kit";
import { EditedSummary } from "./kit/CalculatorPage";
import { parseSettings, SettingsProvider } from "./kit/settings";
import { FormResultContext, NumericErrors, type FormResult } from "./kit/useCalculation";
import { localeLabel, setLocale, textDirectionFor, useLocale } from "./locale";

/**
 * Every hand-crafted form, collected from `src/calculators/*.tsx`: each file
 * exports a `calculator` naming the engine calculator it renders. Anything
 * not here shows the "Form coming soon" placeholder plus the JSON panel.
 */
const IMPLEMENTED: Record<string, CalculatorModule> = Object.fromEntries(
  Object.values(
    import.meta.glob<{ calculator?: CalculatorModule }>("./calculators/*.tsx", { eager: true }),
  ).flatMap((module) => (module.calculator ? [[module.calculator.name, module.calculator]] : [])),
);

/**
 * The shortlist that sits at the top of the sidebar. Ordering reflects
 * the user's stated priorities for the first GUI cut: FeverPAIN as the
 * MVP, then CHA2DS2-VASc and QRISK3 (both politically high-impact - QRISK3
 * is still not implemented in EMIS or SystmOne).
 */
const FEATURED = ["feverpain", "cha2ds2vasc", "qrisk3"];

const DEFAULT_CALCULATOR = "feverpain";

const DOCS_URL = "https://ohtf.github.io/clincalc/";

const SIDEBAR_WIDTH = { initial: 360, min: 260, max: 640, step: 16 };
const SIDEBAR_STORAGE_KEY = "clincalc.sidebarWidth";

function clampSidebarWidth(width: number): number {
  return Math.round(Math.min(SIDEBAR_WIDTH.max, Math.max(SIDEBAR_WIDTH.min, width)));
}

function useSidebarWidth(): [number, (width: number) => void] {
  const [width, setWidth] = useState(() => {
    try {
      const stored = Number(localStorage.getItem(SIDEBAR_STORAGE_KEY));
      return stored ? clampSidebarWidth(stored) : SIDEBAR_WIDTH.initial;
    } catch {
      return SIDEBAR_WIDTH.initial;
    }
  });

  useEffect(() => {
    try {
      localStorage.setItem(SIDEBAR_STORAGE_KEY, String(width));
    } catch {
      // Storage can be unavailable (private browsing); the width just won't persist.
    }
  }, [width]);

  return [width, (next) => setWidth(clampSidebarWidth(next))];
}

/** Drag handle on the sidebar's inner edge; also keyboard-operable. */
function SidebarResizer({
  width,
  onResize,
}: {
  width: number;
  onResize: (width: number) => void;
}) {
  const [dragging, setDragging] = useState(false);

  const onPointerDown = (e: ReactPointerEvent<HTMLDivElement>) => {
    e.preventDefault();
    const handle = e.currentTarget;
    const startX = e.clientX;
    const startWidth = width;
    const direction = document.documentElement.dir === "rtl" ? -1 : 1;
    handle.setPointerCapture(e.pointerId);
    setDragging(true);
    const onMove = (ev: PointerEvent) =>
      onResize(startWidth + direction * (ev.clientX - startX));
    const onUp = () => {
      handle.removeEventListener("pointermove", onMove);
      handle.removeEventListener("pointerup", onUp);
      handle.removeEventListener("pointercancel", onUp);
      setDragging(false);
    };
    handle.addEventListener("pointermove", onMove);
    handle.addEventListener("pointerup", onUp);
    handle.addEventListener("pointercancel", onUp);
  };

  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    const moves: Record<string, number> = {
      ArrowLeft: width - SIDEBAR_WIDTH.step,
      ArrowRight: width + SIDEBAR_WIDTH.step,
      Home: SIDEBAR_WIDTH.min,
      End: SIDEBAR_WIDTH.max,
    };
    if (e.key in moves) {
      e.preventDefault();
      onResize(moves[e.key]);
    }
  };

  return (
    <Box
      visibleFrom="md"
      className="sidebar-resizer"
      data-dragging={dragging || undefined}
      role="separator"
      aria-orientation="vertical"
      aria-label="Resize calculator list"
      aria-valuenow={width}
      aria-valuemin={SIDEBAR_WIDTH.min}
      aria-valuemax={SIDEBAR_WIDTH.max}
      title="Drag to resize; double-click to reset"
      tabIndex={0}
      onPointerDown={onPointerDown}
      onKeyDown={onKeyDown}
      onDoubleClick={() => onResize(SIDEBAR_WIDTH.initial)}
    />
  );
}

function selectionFromHash() {
  const hash = window.location.hash;
  if (runtime === "web" && hash.includes("?")) {
    const example = reviewCases.find((item) => caseHash(item) === hash);
    if (example) return { name: example.calculator, example };
    const split = hash.indexOf("?");
    const name = hash.slice(1, split);
    const query = hash.slice(split + 1);
    const initial = parseSettings(query, IMPLEMENTED[name]?.settings);
    if (!initial) return { name: "", invalid: true };
    return { name, initial };
  }
  try {
    return { name: decodeURIComponent(hash.slice(1)) || DEFAULT_CALCULATOR };
  } catch {
    return { name: "", invalid: true };
  }
}

// Scope both the form and its JSON mirror to one visit, including when a
// bookmark changes just the settings on the current calculator.
function CalculatorLayout({ calc, initial }: { calc: CalcSummary; initial?: Record<string, string> }) {
  const [result, setResult] = useState<FormResult | null>(null);
  const [invalidFields, setInvalidFields] = useState(new Set<string>());
  const report = useCallback((id: string, invalid: boolean) => {
    setInvalidFields((previous) => {
      if (previous.has(id) === invalid) return previous;
      const next = new Set(previous);
      if (invalid) next.add(id);
      else next.delete(id);
      return next;
    });
  }, []);
  const form = IMPLEMENTED[calc.name];
  const Body = form?.Component;
  const web = runtime === "web";
  return (
    <div className="calc-layout">
      <div className="calc-layout-form">
        <FormResultContext.Provider value={setResult}>
          <NumericErrors.Provider value={{ invalid: invalidFields.size > 0, report }}>
            {Body && form.settings ? (
              <SettingsProvider name={calc.name} settings={form.settings} initial={initial} web={web}>
                <Body />
              </SettingsProvider>
            ) : Body ? <Body /> : <ComingSoon calc={calc} />}
          </NumericErrors.Provider>
        </FormResultContext.Provider>
        {web && reviewCases.filter((item) => item.calculator === calc.name).map((item) => (
          <Anchor key={item.id} href={caseHash(item)} display="block" mt="md">
            Try synthetic case: {item.id}
          </Anchor>
        ))}
      </div>
      <div className="calc-layout-engine">
        <EnginePanel calc={calc} crafted={!!Body} fromForm={result} />
      </div>
    </div>
  );
}

function ComingSoon({ calc }: { calc: CalcSummary }) {
  return (
    <Stack gap="md" maw={620}>
      <Title order={1} size="h2">{calc.title}</Title>
      <Text c="dimmed">{calc.description}</Text>
      <Box
        p="lg"
        style={{
          border: "1px dashed var(--mantine-color-default-border)",
          borderRadius: "var(--mantine-radius-md)",
        }}
      >
        <Text fw={600} mb={4}>
          Form coming soon
        </Text>
        <Text size="sm" c="dimmed">
          The scoring logic for this calculator already ships in the engine -
          the forms are being built calculator by calculator, each one
          hand-crafted so it fits the clinical question. Until then you can run
          it below by filling in its input template, exactly as{" "}
          <code>{`clincalc calc ${calc.name}`}</code> does on the command line.
        </Text>
      </Box>
    </Stack>
  );
}

/**
 * Shown on every page of the hosted browser build. Deliberately not
 * dismissable: see regulatory/position-published-source-not-a-device.md
 * section 6 - the web playground is demarcated as an evaluation tool.
 */
function PlaygroundNotice() {
  return (
    <Group
      gap="xs"
      px={{ base: "sm", sm: "lg" }}
      h={{ base: 54, sm: 36 }}
      wrap="nowrap"
      bg="var(--mantine-color-yellow-light)"
      role="note"
      aria-label="Evaluation playground notice"
    >
      <IconAlertTriangle size={16} style={{ flexShrink: 0 }} />
      <Text size="xs" fw={600}>
        Evaluation only. No clinical use. Do not enter patient data.
        <Text span size="xs" fw={400} visibleFrom="sm" inherit>
          {" "}
          Calculations run in this browser.
        </Text>
      </Text>
    </Group>
  );
}

function Unavailable({ calc }: { calc: CalcSummary }) {
  const [response, setResponse] = useState<CalculationResponse | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    setResponse(null);
    setError(null);
    calculate(calc.name, {})
      .then((result) => {
        if (active) setResponse(result);
      })
      .catch((reason: unknown) => {
        if (active) setError(String(reason));
      });
    return () => {
      active = false;
    };
  }, [calc.name]);

  return (
    <Stack gap="md" maw={720}>
      <Group gap="sm">
        <Title order={1} size="h2">{calc.title}</Title>
        <Badge color={calc.proprietary ? "red" : "orange"} variant="light">
          unavailable
        </Badge>
      </Group>
      <Text c="dimmed">{calc.description}</Text>
      <Box
        p="lg"
        style={{
          border: "1px solid var(--mantine-color-default-border)",
          borderRadius: "var(--mantine-radius-md)",
        }}
      >
        {!response && !error && <Loader size="sm" />}
        {error && (
          <Stack gap="xs">
            <Text fw={600} c="red">
              Could not load unavailability details
            </Text>
            <Text size="sm" c="dimmed">
              {error}
            </Text>
          </Stack>
        )}
        {response && (
          <Stack gap="sm">
            <Text fw={600}>{asText(response.result)}</Text>
            <Text size="sm">{response.interpretation}</Text>
            <Text
              component="a"
              href={response.reference}
              target="_blank"
              rel="noreferrer"
              size="sm"
            >
              Review source
            </Text>
          </Stack>
        )}
      </Box>
    </Stack>
  );
}

function Brand() {
  return (
    <Group gap="sm" wrap="nowrap" style={{ minWidth: 0 }}>
      <img
        src={logoUrl}
        alt=""
        aria-hidden
        width={28}
        height={28}
        style={{ flexShrink: 0 }}
      />
      <Box style={{ minWidth: 0 }}>
        <Text className="brand-wordmark" fz="xl" c="teal">
          clincalc
        </Text>
        <Text size="xs" c="dimmed" lh={1.2} visibleFrom="xs">
          open clinical calculators
        </Text>
      </Box>
    </Group>
  );
}

function ColorSchemeToggle() {
  const { toggleColorScheme } = useMantineColorScheme();
  const isDark = useComputedColorScheme() === "dark";
  return (
    <ActionIcon
      variant="subtle"
      color="gray"
      onClick={() => toggleColorScheme()}
      title={isDark ? "Switch to light mode" : "Switch to dark mode"}
    >
      {isDark ? <IconSun size={18} /> : <IconMoon size={18} />}
    </ActionIcon>
  );
}

/**
 * The locale picker. Options come from `compiled_locales` rather than a
 * hard-coded list, so the GUI never drifts from what the engine actually
 * ships. No calculator advertises a non-English bundle yet, so picking
 * `es`/`ca` today only changes CLI/REST/MCP-visible metadata that already
 * falls back to English everywhere here too - this is the plumbing ready
 * for when a calculator's first reviewed translation lands.
 */
function LocalePicker() {
  const locale = useLocale();
  const [options, setOptions] = useState<string[]>(["en"]);

  useEffect(() => {
    compiledLocales()
      .then(setOptions)
      .catch(() => {
        // Keep the English-only default; the catalogue load error (if any)
        // is already surfaced elsewhere.
      });
  }, []);

  if (options.length <= 1) return null;

  return (
    <Select
      aria-label="Locale"
      leftSection={<IconLanguage size={16} />}
      data={options.map((tag) => ({ value: tag, label: localeLabel(tag) }))}
      value={locale}
      onChange={(value) => value && setLocale(value)}
      size="xs"
      w={120}
      allowDeselect={false}
      comboboxProps={{ withinPortal: true }}
    />
  );
}

export default function App() {
  const locale = useLocale();
  const [calcs, setCalcs] = useState<CalcSummary[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [selection, setSelection] = useState(selectionFromHash);
  const [visit, setVisit] = useState(0);
  const [edited, setEdited] = useState(false);
  const [pendingLink, setPendingLink] = useState<HashChangeEvent | null>(null);
  const main = useRef<HTMLElement>(null);
  const { name: selected, example, invalid, initial } = selection;
  const [query, setQuery] = useState("");
  const [mobileNavOpen, setMobileNavOpen] = useState(false);
  const mobile = useMediaQuery("(max-width: 61.99em)");
  const menuOpen = mobile && mobileNavOpen;
  const trap = useFocusTrap(!!menuOpen);
  const burger = useRef<HTMLButtonElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const sidebar = useRef<HTMLDivElement>(null);
  const [sidebarWidth, setSidebarWidth] = useSidebarWidth();

  useEffect(() => {
    if (!mobile) setMobileNavOpen(false);
  }, [mobile]);

  function closeMenu() {
    setMobileNavOpen(false);
    burger.current?.focus();
  }

  function focusCalculator() {
    setMobileNavOpen(false);
    requestAnimationFrame(() => main.current?.focus({ preventScroll: true }));
  }

  // AppShell scrolls its own pane. Start each visit at the heading so a
  // bookmark's settings are visible even after leaving a long form.
  useLayoutEffect(() => {
    main.current?.scrollTo(0, 0);
  }, [visit]);

  useEffect(() => {
    listCalculators()
      .then(setCalcs)
      .catch((e: unknown) => setError(String(e)));
  }, [locale]);

  function openLink() {
    setSelection(selectionFromHash());
    focusCalculator();
    // Editing linked settings uses replaceState, which does not fire
    // hashchange. Even a return to the original hash is a fresh visit.
    setVisit((n) => n + 1);
  }

  useEffect(() => {
    const onHashChange = (event: HashChangeEvent) => {
      if (!edited) return openLink();
      // Keep the address consistent with the draft during the decision.
      window.history.replaceState(window.history.state, "", event.oldURL);
      setMobileNavOpen(false);
      setPendingLink(event);
    };
    const warn = (event: BeforeUnloadEvent) => {
      event.preventDefault();
      event.returnValue = true;
    };
    if (edited) window.addEventListener("beforeunload", warn);
    window.addEventListener("hashchange", onHashChange);
    return () => {
      window.removeEventListener("hashchange", onHashChange);
      window.removeEventListener("beforeunload", warn);
    };
  }, [edited]);

  const q = query.trim().toLowerCase();
  // An exact calculator name takes precedence over mentions in other
  // descriptions (for example FEUrea's comparison with FENa).
  const exact = calcs?.find((c) => c.name === q);
  const filtered = exact ? [exact] : (calcs ?? []).filter((c) => {
    if (!q) return true;
    return (
      c.name.includes(q) ||
      c.title.toLowerCase().includes(q) ||
      c.description.toLowerCase().includes(q) ||
      IMPLEMENTED[c.name]?.clinicalContext?.toLowerCase().includes(q) ||
      c.tags.some((t) => t.includes(q))
    );
  });

  // Featured calcs at the top (in declared order); everything else
  // alphabetically below.
  const featured = filtered.filter((c) => FEATURED.includes(c.name));
  featured.sort((a, b) => FEATURED.indexOf(a.name) - FEATURED.indexOf(b.name));
  const others = filtered
    .filter((c) => !FEATURED.includes(c.name))
    .sort((a, b) => a.title.localeCompare(b.title));

  const current = calcs?.find((c) => c.name === selected) ?? null;
  const invalidLink = invalid || (calcs && !current);
  const language = current?.content_locale ?? "en";

  useEffect(() => {
    document.documentElement.lang = language;
    document.documentElement.dir = textDirectionFor(language);
    document.title = current ? `${current.title} - clincalc` : "clincalc";
  }, [current, language]);

  const web = runtime === "web";

  return (
    <AppShell
      header={{ height: web ? { base: 110, sm: 92 } : 56 }}
      navbar={{
        width: sidebarWidth,
        breakpoint: "md",
        collapsed: { mobile: !mobileNavOpen },
      }}
      padding="lg"
    >
      <Modal opened={!!pendingLink} onClose={() => setPendingLink(null)} title="Discard your edited summary?">
        <Stack>
          <Text>Leaving this calculator clears your form and edited summary.</Text>
          <Group justify="flex-end">
            <Button variant="default" onClick={() => setPendingLink(null)}>Stay here</Button>
            <Button onClick={() => {
              if (!pendingLink) return;
              window.history.replaceState(window.history.state, "", pendingLink.newURL);
              setPendingLink(null);
              openLink();
            }}>Discard and leave</Button>
          </Group>
        </Stack>
      </Modal>
      <AppShell.Header>
        {web && <PlaygroundNotice />}
        <Group h={56} px={{ base: "sm", sm: "lg" }} justify="space-between" wrap="nowrap">
          <Group gap="sm" wrap="nowrap">
            <Burger
              ref={burger}
              aria-expanded={mobileNavOpen}
              aria-controls="catalogue"
              opened={mobileNavOpen}
              onClick={() => setMobileNavOpen((open) => !open)}
              hiddenFrom="md"
              size="sm"
              aria-label="Toggle calculator navigation"
            />
            <Brand />
          </Group>
          <Group gap="xs" wrap="nowrap">
            <Box visibleFrom="sm">
              <LocalePicker />
            </Box>
            <ColorSchemeToggle />
            <ActionIcon
              variant="subtle"
              color="gray"
              component="a"
              href={DOCS_URL}
              target="_blank"
              rel="noreferrer"
              title="Documentation"
            >
              <IconBook size={18} />
            </ActionIcon>
            <ActionIcon
              variant="subtle"
              color="gray"
              component="a"
              href="https://github.com/ohtf/clincalc"
              target="_blank"
              rel="noreferrer"
              title="View on GitHub"
            >
              <IconBrandGithub size={18} />
            </ActionIcon>
          </Group>
        </Group>
      </AppShell.Header>

      <AppShell.Navbar id="catalogue" ref={trap} aria-label="Calculator catalogue" p="sm"
        inert={mobile && !mobileNavOpen}
        onKeyDown={(event) => {
          if (event.key === "Escape" && menuOpen) closeMenu();
        }}>
        <SidebarResizer width={sidebarWidth} onResize={setSidebarWidth} />
        <Stack gap="xs" h="100%">
          {menuOpen ? (
            <Button variant="default" onClick={closeMenu}>Close catalogue</Button>
          ) : (
            <button className="skip-catalogue" onClick={focusCalculator}>Skip to calculator</button>
          )}
          <TextInput
            ref={search}
            data-autofocus
            aria-label="Filter calculators"
            placeholder="Filter calculators…"
            leftSection={<IconSearch size={14} />}
            value={query}
            onChange={(e) => {
              setQuery(e.currentTarget.value);
              sidebar.current?.scrollTo(0, 0);
            }}
            onKeyDown={(event) => {
              if (event.nativeEvent.isComposing) return;
              const first = sidebar.current?.querySelector<HTMLAnchorElement>("a[href]");
              if (event.key === "Enter" && q && first) first.click();
              if (event.key === "ArrowDown" && first) {
                event.preventDefault();
                first.focus();
              }
              if (event.key === "Escape" && !menuOpen) setQuery("");
            }}
            size="sm"
          />
          <Box className="sidebar-scroll" ref={sidebar} tabIndex={-1}>
            <Stack gap={2}>
              {calcs && !filtered.length && (
                <Stack p="sm" gap="xs">
                  <Text>No calculators match your search.</Text>
                  <Button variant="default" onClick={() => {
                    setQuery("");
                    search.current?.focus();
                  }}>Clear search</Button>
                </Stack>
              )}
              {!calcs && !error && (
                <Center py="xl">
                  <Loader size="xs" />
                </Center>
              )}
              {error && (
                <Text size="sm" c="red" p="sm">
                  {error}
                </Text>
              )}

              {featured.length > 0 && (
                <Text size="xs" tt="uppercase" c="dimmed" px="sm" pt={6}>
                  Featured
                </Text>
              )}
              {featured.map((c) => (
                <CalcLink
                  key={c.name}
                  calc={c}
                  active={!example && selected === c.name}
                  implemented={c.name in IMPLEMENTED}
                  onClick={focusCalculator}
                />
              ))}

              {others.length > 0 && (
                <Text size="xs" tt="uppercase" c="dimmed" px="sm" pt="md">
                  {featured.length ? "Other calculators" : "Calculators"} ({others.length})
                </Text>
              )}
              {others.map((c) => (
                <CalcLink
                  key={c.name}
                  calc={c}
                  active={!example && selected === c.name}
                  implemented={c.name in IMPLEMENTED}
                  onClick={focusCalculator}
                />
              ))}
            </Stack>
          </Box>

          <Text size="xs" c="dimmed" px="sm" role="status">
            {query.trim() ? `${filtered.length} of ` : ""}{calcs?.length ?? 0} calculators
          </Text>
        </Stack>
      </AppShell.Navbar>

      <AppShell.Main className="app-main" ref={main} tabIndex={-1} inert={menuOpen}
        aria-label={current?.title ?? "Calculator"}>
        {error && (
          <Center h="60vh">
            <Stack gap="xs" maw={560}>
              <Title order={2} c="red">
                Could not load calculators
              </Title>
              <Text c="dimmed">
                The desktop shell opened, but the calculator catalogue could not
                be loaded from the Rust engine.
              </Text>
              <Text
                component="pre"
                size="sm"
                c="red"
                style={{ whiteSpace: "pre-wrap" }}
              >
                {error}
              </Text>
            </Stack>
          </Center>
        )}
        {!error && invalidLink && (
          <Stack align="flex-start">
            <Text role="alert">{invalid ? "Unknown test case or invalid settings." : "Unknown calculator."} Check the link or select a calculator.</Text>
            <Button onClick={() => {
              setQuery("");
              if (mobile) setMobileNavOpen(true);
              else search.current?.focus();
            }}>Search calculators</Button>
          </Stack>
        )}
        {current && language !== locale && (
          <Text size="sm" mb="md">This calculator is available in {localeLabel(language)}. A reviewed {localeLabel(locale)} translation is unavailable.</Text>
        )}
        {!error && !invalidLink && !current && (
          <Center h="60vh">
            <Loader />
          </Center>
        )}
        {!error && current?.unavailable && <Unavailable calc={current} />}
        {!error && current && !current.unavailable && example && (
          <Box maw={920}>
            <EnginePanel key={`${caseHash(example)}:${locale}`} calc={current} crafted={false} example={example} />
          </Box>
        )}
        {!error && current && !current.unavailable && !example && (
          <EditedSummary.Provider value={setEdited}>
            <CalculatorLayout key={visit} calc={current} initial={initial} />
          </EditedSummary.Provider>
        )}
      </AppShell.Main>
    </AppShell>
  );
}

function CalcLink({
  calc,
  active,
  implemented,
  onClick,
}: {
  calc: CalcSummary;
  active: boolean;
  implemented: boolean;
  onClick: () => void;
}) {
  return (
    <NavLink
      active={active}
      href={`#${encodeURIComponent(calc.name)}`}
      aria-current={active ? "page" : undefined}
      onClick={(event) => {
        if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
        // The current form may have an empty hash or linked preferences.
        // Selecting it again must not start a new visit and erase inputs.
        if (active) event.preventDefault();
        onClick();
      }}
      label={
        <Group justify="space-between" wrap="nowrap" gap="xs">
          <Text size="sm" lang={calc.content_locale} style={{ minWidth: 0 }}>
            {calc.title}
          </Text>
          {calc.unavailable && (
            <Badge
              size="md"
              color={calc.proprietary ? "red" : "orange"}
              variant="light"
              style={{ flexShrink: 0 }}
            >
              unavailable
            </Badge>
          )}
          {!calc.unavailable && !implemented && (
            <Badge size="md" color="gray" variant="light" style={{ flexShrink: 0 }}>
              JSON only
            </Badge>
          )}
        </Group>
      }
      description={
        <Text size="xs" c="dimmed">
          {calc.name}
        </Text>
      }
    />
  );
}
