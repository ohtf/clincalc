<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Desktop GUI

`clincalc` ships a native desktop GUI alongside the CLI. This file is the design spec; the living code lives in [`gui/`](../gui/) and the operational details in [`gui/README.md`](../gui/README.md).

## Goals

1. **Native desktop install** on Windows, macOS, and Linux. Single signed installer per platform; no runtime to pre-install (modern Windows ships WebView2 with Edge, Tauri uses it).
2. **Soft interoperability is the headline.** Every calculator's result is presented as an editable, paste-ready text block with a prominent **Copy** button. Clinician edits before copying are preserved. This is the design feature, not an afterthought.
3. **Same engine, same results.** The GUI calls `clincalc` directly via a Tauri command - no parallel scoring implementation. A FeverPAIN score in the GUI is byte-identical to `clincalc calc feverpain --input ...`.
4. **Sibling product family.** The GUI shares GitEHR's teal primary colour, Mantine components and AppShell sidebar navigation. It uses OHTF's self-hosted typefaces.
5. **One UI per calculator, hand-crafted.** No schema-driven form generator. The CLI surface (`clincalc calc <name>` template, `--schema`) handles the generic case; clinician-facing UIs need hand-tuned hints, ordering, and units per calculator.

## Non-goals

- Replacing the CLI. Pipelines, automation, and embedding remain the CLI's job. The GUI is *for clinicians at a desk*; its web build is for evaluating clincalc.
- Storing patient data. The GUI is stateless across sessions; calculations are local and ephemeral. (If a host like GitEHR embeds `clincalc`, *it* records results into its journal - the standalone `clincalc` GUI does not.)
- Cloud sync, accounts, telemetry. Local-first, no network beyond opening links to external references on user click.

## Stack (matches GitEHR)

- **Tauri 2** - Rust backend, system webview frontend, ~10 MB installer.
- **React 19 + Mantine 9 + TypeScript** - component library and theme.
- **Vite 8** - build tool / dev server.
- **`@tabler/icons-react`** - icon set used throughout Mantine docs.
- Fonts: **Atkinson Hyperlegible Next** (body and headings) and **Atkinson Hyperlegible Mono** (code), bundled with both targets and their SIL Open Font Licences.
- Primary colour: **teal** (matches `docs/stylesheets/extra.css`).

## Layout

- AppShell with 56px header + sidebar + main pane. The sidebar defaults to 360px and is user-resizable (260-640px, by drag or arrow keys on its edge, double-click to reset), remembered in `localStorage`; below the `md` breakpoint it becomes a burger menu.
- Layout rules respond to the main pane's width (CSS container queries in `App.css`), not the viewport's, because the sidebar width varies.
- When the main pane is at least 1400px wide, the engine panel moves into a sticky column to the right of the calculator, so the form and its JSON are visible together; otherwise it sits below.
- Sidebar: filter by name, tag, description or clinical context. An exact calculator identifier takes precedence. Enter opens the first match for a non-empty search. Selecting the current form keeps its inputs and linked preferences. Keyboard users can skip the list or tab through the links. The mobile menu contains focus until selection or dismissal.
- Each calculator's main pane uses a two-card layout: form on the left, live result on the right.
- The **paste-ready summary** includes the form result, its reference and engine version. The playground also records the same build revision as the issue draft (`local` if unknown). Copy uses the visible preview including edits. After recalculation the previous draft stays available for comparison. Copying is disabled until the user discards that draft. Reset and switching calculators ask before discarding edits. Drafts live only for the current visit.
- **Reset** also asks before clearing fields that differ from their initial values, including partial or invalid entries. Cancel has initial focus. The comparison covers the form controls only. Opening a settings link establishes the initial choices for that visit, so an untouched linked form resets immediately.
- **FeverPAIN** requires at least one ticked criterion or explicit confirmation that none apply. Clearing the last criterion or resetting the form returns it to an incomplete state without a score, prescribing interpretation or copyable summary. The confirmation stays in the GUI. A confirmed zero sends the existing five boolean inputs set to false.
- **Checklist review.** Forms using `useReviewedCalculation` withhold the result, summary and populated JSON until the user confirms the findings. A changed request, invalid numeric entry or reset cancels confirmation. Duke-ISCVID explicitly distinguishes a documented temperature from confirmation that no valid measurement was documented.
- Recompute on every input change. No "Calculate" button. The cost of a round-trip to Rust for any calculator we'd ship is sub-millisecond.

## One frontend, two runtimes

The same React frontend also ships as the **web playground** at <https://ohtf.github.io/clincalc/try/>. `gui/src/api/calc.ts` is the only file that knows which runtime it is in (`isTauri()`): on the desktop it calls the Tauri commands in `src-tauri/src/lib.rs`; in a browser it calls `clincalc-wasm`, the engine compiled to WebAssembly, whose exports mirror those commands exactly. Calculator components never know the difference, so a hand-crafted form lands on both surfaces in the same change.

`vite.config.ts` selects the target: `CLINCALC_TARGET=web` (set by `s/web-build` and `s/web-dev`) aliases `clincalc-wasm` to the real package; the desktop build gets a stub and carries no WebAssembly. Asset paths are relative, so the web build can sit at any subpath.

Web-only differences, all keyed off the runtime rather than separate code paths:

- **Playground notice.** A non-dismissable strip at the top of every page identifies the playground as an evaluation tool, excludes clinical use and explains that calculations run locally. See `regulatory/position-published-source-not-a-device.md` section 6.
- **Engine panel open by default** (collapsed on the desktop).
- **Mobile layouts matter.** Form and result cards stack when the main pane is under 720px (`.calc-columns` in `App.css`).

`#name` in the URL selects a calculator on both runtimes, so pages are linkable (`try/#acmi`). Only an empty fragment opens the default calculator. Unknown names show a search action and no score.

### Numeric entry

The shared field checks the complete typed or pasted text before converting it to a number. Use a decimal point and a leading minus for signed values. Qualifiers, exponents, commas, units and excess decimal places cause an inline error. An invalid optional measurement blocks the calculation until corrected or cleared. A blank optional measurement follows the calculator's usual rules.

### Web bookmarks

`#name?key=value&key2=value2` restores reusable settings only. Each form opts in by declaring a subset of its visible choices. The same option lists drive the controls and link validation. Unit selectors and selected calculation methods qualify. Measurements, clinical assertions, prescriptions, dates, demographics and free text do not. `#name?case=id` is reserved for bundled synthetic examples and cannot be combined with settings.

The playground rejects an invalid fragment as a whole. A fresh visit starts with a new form and JSON panel, including navigation between bookmarks for the same calculator. Linked choices are summarised above the form and remain editable. The form must clear any preference whose control becomes hidden. The usual validation and Rust scoring paths apply.

Changing an existing unit or marker clears only the measurements whose meaning changes. The first selection from an unselected control can label a number entered before the unit. Changing a preselected default counts as a switch. This applies in both runtimes with or without a bookmark.

An ordinary visit keeps choices out of the address until the user explicitly adds settings. Once linked, changes replace the current history entry. Reset removes the settings. Copying a settings link uses the playground path and declared preferences only. Browser history and bookmark sync can retain the fragment. GitHub drafts exclude all user settings and entries.

## The engine panel ("JSON input")

With every available calculator, hand-crafted or not, sits the engine contract: the exact JSON request the engine received, its JSON response, and the same call as a `clincalc calc` command, a `curl` against `clincalc api`, and a Python snippet. This is deliberate positioning: clincalc is not another web calculator but an engine that EPRs and pipelines can embed, and the panel shows that layer directly.

- **Template** shows the input shape while the form is incomplete. Quoted placeholders prevent execution by button or keyboard. **Following form** shows the completed request and response published by `useCalculation` for that visit.
- Editing the request starts **Independent JSON**. The request and its result survive form changes. **Restore from form** returns to the current form request or template. The clipboard preview always belongs to the form.
- For a calculator without a form, the "Form coming soon" placeholder points to the panel, which starts from the input template `clincalc calc <name>` prints. That is the CLI contract in the browser, not a generated form, so it does not contradict the hand-crafting rule below.
- The panel's own runs are not recorded as form state.

## Implemented baseline

Each hand-crafted form lives in one file in `gui/src/calculators/` built on the kit in `gui/src/kit/` (see `gui/README.md`, "Adding a calculator UI"). A calculator added to the engine without a form shows "Form coming soon" plus the engine panel; entries withheld for rights or safety reasons show the engine's unavailability explanation and no panel.

The kit encodes the safety rules every form follows: numbers start empty and an empty or out-of-range value keeps the form incomplete (the engine is never called with partial input, and a result never outlives its input); choices with no safe default start unselected; and band names and colours come only from the engine's own `working` values, never from thresholds written into the form.

Open GUI and distribution work is tracked by stable ID in [`spec/roadmap.md`](roadmap.md), especially `GUI-*` and `REL-*` items.

## Distribution

Tauri produces `.exe` (NSIS), `.msi`, `.app` / `.dmg`, `.deb` / `.rpm` / `.AppImage` from one codebase. Windows code-signing, updater support, and release cadence are tracked in [`spec/roadmap.md`](roadmap.md).

## Why not auto-generate forms?

A calculator's `input_schema()` is sufficient for the CLI's generic placeholder (one regular shape across 52 calculators is the whole point of the CLI design). But clinical UIs need:

- Question wording that matches how a clinician thinks (not the machine field name).
- Helpful inline hints, units, and ranges per input.
- Ordering by clinical flow, not alphabetical.
- Custom widgets where appropriate (BMI calculator? Date pickers? Visual analogue scales?).
- Sense-checks and warnings the schema can't express ("are you SURE eGFR is < 5?").

A generic form renderer can be *good enough* for an internal admin panel; it is not good enough for a tool a clinician trusts at the bedside. Hand-crafting each form is more work upfront but it is the safe path. The FeverPAIN component (`gui/src/calculators/FeverPain.tsx`) is the reference shape; clone it and adapt.
