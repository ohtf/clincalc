# How it works

The CLI, desktop GUI and MCP tools call the same Rust scoring engine. Each interface collects inputs and presents results differently. This page explains how to embed `clincalc` and what the host must handle.

## One core, many surfaces

```text
              ┌────────────────────────────────┐
              │   clincalc (leaf crate)        │
              │   scoring logic + result schema │
              │   deps: serde, serde_json only  │
              │   NO host, NO async runtime     │
              └─────────────────┬──────────────┘
                                │  (every arrow points in)
        ┌───────────────────────┼───────────────────────┐
        │                       │                       │
   ┌─────────┐         ┌────────────────┐       ┌──────────────┐
   │clincalc│         │ clincalc/host │       │ host GUI     │
   │(cli feat)│        │ server tools   │       │ (e.g. Tauri) │
   │  CLI    │        │ MCP driven    │       │ direct calls │
   │          │        │ registry       │       │ into core    │
   └─────────┘         └────────────────┘       └──────────────┘
        ▲                       ▲                       ▲
        └─ every surface enumerates clincalc::all() ──┘
```

The dependency arrows all point **into** `clincalc`; the core never depends on anything above it.

### Why this matters

- Registering a calculator in `clincalc::all()` makes it available to `clincalc calc`, MCP and the GUI's JSON panel. A custom form takes additional work.
- Each host must preserve the meaning of inputs, units, thresholds and warnings when displaying or copying a result.
- `clincalc` is **embeddable**. It has no opinions about your host, no global state, no clock, and no I/O.

## The crate

### `clincalc` - the leaf engine (default-features off)

Pure, deterministic scoring. The trait every calculator implements:

```rust
pub trait Calculator {
    fn name(&self) -> &'static str;             // stable; CLI subcommand / MCP tool name
    fn title(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn reference(&self) -> &'static str;
    fn license(&self) -> CalculatorLicense;     // distribution licence + URL
    fn input_schema(&self) -> serde_json::Value;
    fn input_template(&self) -> serde_json::Value;
    fn calculate(&self, input: &serde_json::Value)
        -> Result<CalculationResponse, CalcError>;
}
```

`clincalc::all()` returns every registered calculator; `clincalc::get(name)` resolves one by name. Both are what every surface dispatches through.

Pass external JSON to `calculate` or `calculate_for`. These methods check for named fields, including in nested objects. Direct Serde deserialisation into a Rust `Input` can accept values by position or interpret an object such as `{"normal":null}` as a choice. Use `compute` when you already have typed observations.

**Leaf discipline**: with `default-features = false`, `clincalc` depends only on `serde` and `serde_json` - not on `tokio`, not on a host, not on a network library. The CLI's `clap` / `anyhow` are optional, behind the default `cli` feature, and the leaf build is tested with `--no-default-features`. This is non-negotiable and CI-enforced. It is what makes the calculators trivially auditable and trivially embeddable.

### The `cli` feature - CLI surface, library module + binary

The `cli` feature (on by default) adds the `clincalc::cli` module and the `clincalc` binary. All CLI behaviour lives in `clincalc::cli::run` so host CLIs reuse it verbatim. The standalone `clincalc` binary is a thin wrapper around it. The same library is what a host like GitEHR calls for `gitehr calc`:

```rust
#[derive(clap::Subcommand)]
enum Commands {
    /// Clinical calculators
    Calc(clincalc::cli::CalcCommand),
}

// dispatch:
Commands::Calc(cmd) => clincalc::cli::run(cmd)?,
```

### The `mcp` feature - local MCP server

The optional `mcp` feature adds `clincalc mcp`, a local stdio MCP server for LLM hosts. It exposes every calculator from `clincalc::all()` as a tool named `clincalc_<name>`, with `input_schema()` as the MCP `inputSchema` and `calculate(value)` as the tool body. See [MCP server](mcp.md) for installation and host configuration.

MCP dependencies live behind the `mcp` feature. They do not affect the `default-features = false` leaf engine.

### The web playground - the engine in your browser

The [web playground](https://ohtf.github.io/clincalc/try/) uses the desktop GUI's frontend and the same Rust engine compiled to WebAssembly (`clincalc-wasm`, built with `default-features = false`). Scoring runs locally in your browser.

The playground can include changes since the latest release. The unedited form summary includes the web build revision so you can identify the source even if the version number is unchanged. Keep the revision when reporting a problem with a synthetic case.

It is an evaluation tool for exploring `clincalc`, not for clinical decisions about real patients, and says so on every page.

Some forms ask you to confirm that you have reviewed each criterion. Leave the form incomplete if a required finding is unknown. Changing the findings clears confirmation. When sending JSON directly, check each value yourself. A `false` value can change the result.

The **JSON input** panel shows the engine request and response alongside command line, REST and Python examples. **Template** means the request still needs values. Complete the form to see **Following form**, or replace the placeholders with synthetic values in the editor. Editing the request switches to **Independent JSON**. Select **Run** to calculate separately. **Restore from form** discards the experiment. **Copy form summary** always copies the editable form preview, even if the independent JSON result differs.

You can bookmark reusable settings such as [FENa with separate urine and plasma creatinine units](https://ohtf.github.io/clincalc/try/#fena?urine_creatinine_unit=mmol_l&plasma_creatinine_unit=umol_l). Select the units or method you want, choose **Add settings to URL** and bookmark the page. **Copy settings link** copies a link directly. When you reopen it, check the choices shown above the form and change them in the usual controls. Measurements stay blank. **Reset the form** clears the settings from the address.

Changing a selected unit clears the affected measurements. Check the units before re-entering them. The settings are visible in the link and may be saved in browser history or synced bookmarks. The browser omits the part after `#` from requests to the website. Never enter patient information.

## The result shape

Every computed result, regardless of calculator, is a `CalculationResponse`:

```rust
pub struct CalculationResponse {
    pub calculator: String,        // machine name, e.g. "feverpain"
    pub result: serde_json::Value, // primary value (number or short string)
    pub interpretation: String,    // clinician-facing line(s)
    pub working: serde_json::Map<String, serde_json::Value>,
    pub reference: String,         // primary citation
}
```

- `working` captures every intermediate value, so the result is **re-derivable from the response alone** with no need to re-run the calculation.
- The shape is timestamp-free and id-free. A recording host adds those when it journals the result, so the same response can be deterministically tested and snapshotted.

## Input definitions

Several inputs to clinical scores are not numbers or enums but **clinician-asserted predicates** that are easy to get subtly wrong. CHA2DS2-VASc's "vascular disease", for example, is arterial and explicitly excludes venous thromboembolism.

For these inputs the schema carries a machine-readable definition - **includes**, **excludes**, a cited source, and a draft SNOMED ECL expression. The definition travels in the JSON Schema to every surface, so the CLI, an MCP tool, and a GUI form all show the **same** clinician-validated definition. See `spec/calculator-input-definitions.md` for the design.

## Unavailable on principle

The registry contains 11 confirmed rights-locked entries, two entries awaiting permission or legal review, and one safety-blocked entry. Confirmed rights-locked entries return `unavailable: proprietary`; Norton and SCORE2 / SCORE2-OP return `unavailable: rights-review` without asserting that independent implementation is prohibited. The safety-blocked SAD PERSONS entry returns `unavailable: clinical-safety`, the safety reason, cited evidence, and safer clinical approaches. The latter three are not described or tagged as proprietary, none returns a score, and the SAD PERSONS interpretation warns that it must not be used to reduce observation, referral, treatment, or admission/discharge decisions.

This is deliberate. **Naming the gap is part of the project.** Clinical decision tools that public healthcare relies on should be open, free to use, and auditable; tools that are not should be visible as the licensing problem they are, not silently absent. See the [catalogue](calculators.md#unavailable-on-principle), and [why isn't there an open ADHD scoring tool?](case-studies.md#why-isnt-there-an-open-adhd-scoring-tool) for a worked example of how this happens in practice.

## Embedding `clincalc` in a host

Any application can pull in the engine. The minimum is `clincalc` with `default-features = false` (serde-only); a CLI that wants the ready-made command surface enables the `cli` feature.

### As a CLI subcommand

`gitehr calc` is the worked example: the GitEHR binary's `Calc` variant flattens [`clincalc::cli::CalcCommand`] and dispatches to `clincalc::cli::run`. Adding `gitehr calc` was about a dozen lines and gave it the entire `clincalc` surface for free.

### As an MCP server

The reference `clincalc mcp` server does this directly for local MCP hosts. Embedding applications can also do the same inside their own MCP server: each calculator's `name()` becomes the tool name, `input_schema()` becomes the tool's `inputSchema`, and the tool body calls `calculate(value)`. The LLM and the human are working from the same contract.

### In a desktop GUI

A Tauri (or any) GUI calls the `clincalc` engine over a native command. Inputs come from the form, results render directly - no webview-to-engine round trip, no JS reimplementation, no drift.

## Licensing

- **Original code** (`clincalc`): AGPL-3.0-or-later. Deliberately not available for subsumption into proprietary EHRs; if that service needs to exist, it can be offered as a hosted Calc-API.
- **Algorithms**: most scores are public-domain methods implemented from primary literature. The QRISK3 and QFracture modules are derivative ports of ClinRisk's LGPL-3.0-or-later source, retain that licence, and carry ClinRisk's required disclaimer with every score. Each calculator records its own distribution licence via `clincalc calc <name> --license`.
- **Clinical content** (source references): CC-BY-SA-4.0.

## Quality bars (CI-enforced)

Every commit, every PR:

- `cargo fmt --all --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test` (all calculators; literature-vector tests)
- A registry test asserting every calculator declares a non-empty distribution licence with an `http(s)` evidence URL.

That last test is the structural lock that means **a calculator cannot ship without its basis on record**.
