// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

import { createContext, useContext, useLayoutEffect, useState, type ReactNode } from "react";
import { Button, CopyButton, Group, Stack, Text } from "@mantine/core";
import { IconBookmark, IconLink } from "@tabler/icons-react";
import type { Choice } from "./fields";

/** Only reusable preferences, using the same finite choices as the visible controls. */
export type Settings = Record<string, readonly Choice<string>[]>;
type Values = Record<string, string>;

const fieldLabels: Record<string, string> = {
  acr_unit: "ACR unit",
  hba1c_unit: "HbA1c unit",
  pao2_unit: "PaO₂ unit",
};

export function parseSettings(query: string, settings?: Settings): Values | null {
  if (!settings || !query || query.length > 1024 || query.split("&").includes("")) return null;
  // URLSearchParams strips a second leading '?' and tolerates broken escapes.
  if (query.startsWith("?") || /%(?![0-9a-f]{2})/i.test(query)) return null;
  const values: Values = {};
  for (const [key, value] of new URLSearchParams(query)) {
    if (
      !Object.hasOwn(settings, key) || Object.hasOwn(values, key) ||
      !settings[key].some((option) => option.value === value)
    ) return null;
    values[key] = value;
  }
  return Object.keys(values).length ? values : null;
}

interface State {
  values: Values;
  update: (key: string, value: string | null) => void;
  linked: boolean;
  controls: ReactNode;
}

const Context = createContext<State | null>(null);

type ClearMeasurement = (value: null) => void;

// Measurement settings must declare the fields whose meaning they change.
// Clear them in the same event so the engine never sees a relabelled value.
export function useSetting<S extends Settings, K extends keyof S & string>(
  settings: S,
  key: K,
  ...dependencies: K extends "unit" | `${string}_unit` | "marker"
    ? [ClearMeasurement, ...ClearMeasurement[]] : []
) {
  const state = useContext(Context);
  if (!state) throw new Error("Missing calculator settings provider");
  type Value = S[K][number]["value"];
  const value: Value | null = settings[key].find((o) => o.value === state.values[key])?.value ?? null;
  const update = (next: Value | null) => {
    // A number entered before the first unit choice has no previous unit.
    if (value !== null && value !== next) {
      for (const clear of dependencies) clear(null);
    }
    state.update(key, next);
  };
  return [value, update] as const;
}

export function useBookmarkControls() {
  return useContext(Context);
}

export function SettingsProvider({ name, settings, initial, web, children }: {
  name: string;
  settings: Settings;
  initial?: Values;
  web: boolean;
  children: ReactNode;
}) {
  const [values, setValues] = useState<Values>(initial ?? {});
  const [linked, setLinked] = useState(!!initial);
  const entries = Object.entries(values);
  const query = new URLSearchParams(entries).toString();
  const hash = `#${name}${query ? `?${query}` : ""}`;
  const url = `${window.location.origin}${window.location.pathname}${hash}`;

  // Opt in once. Further changes to the selected preferences replace the same
  // history entry without remounting the form or recording each intermediate edit.
  useLayoutEffect(() => {
    if (!web || !linked) return;
    window.history.replaceState(window.history.state, "", url);
    if (!query) setLinked(false);
  }, [linked, web, url, query]);

  function update(key: string, value: string | null) {
    setValues((previous) => {
      const next = { ...previous };
      if (value === null) delete next[key];
      else next[key] = value;
      return next;
    });
  }

  const controls = web && query && (
    <Stack gap={6}>
      <Text size="sm" role="status">
        <strong>{linked ? "Settings in URL" : "Bookmarkable settings"}:</strong>{" "}
        {entries.map(([key, value]) => {
          const label = settings[key].find((option) => option.value === value)?.label;
          const field = fieldLabels[key] ?? key.replaceAll("_", " ");
          return `${field}: ${label}`;
        }).join("; ")}
      </Text>
      <Group gap="sm">
        {linked ? (
          <Text size="sm">Check these settings before entering values. Bookmark the page to reuse them.</Text>
        ) : (
          <Button variant="default" size="xs" leftSection={<IconBookmark size={16} />} onClick={() => setLinked(true)}>
            Add settings to URL
          </Button>
        )}
        <CopyButton key={url} value={url}>
          {({ copied, copy }) => (
            <Button variant="default" size="xs" leftSection={<IconLink size={16} />} onClick={copy}>
              {copied ? "Link copied" : "Copy settings link"}
            </Button>
          )}
        </CopyButton>
      </Group>
    </Stack>
  );

  return (
    <Context.Provider value={{ values, update, linked, controls }}>
      {children}
    </Context.Provider>
  );
}
