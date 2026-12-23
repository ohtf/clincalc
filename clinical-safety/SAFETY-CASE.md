# Clinical Safety Case Report - clincalc

> **Template Origin**: Community | **ArcKit Version**: arckit-uk-nhs 5.0.3 | **Command**: `/arckit:uk-nhs-dcb0129` | **Filename**: `SAFETY-CASE.md` (DCB0129 manufacturer case)

## Document Control

| Field | Value |
|---|---|
| **Document ID** | `SAFETY-CASE.md` (Marcus Baw SAFETY.md spec convention; no ARC- prefix) |
| **Document Type** | Clinical Safety Case Report (DCB0129 manufacturer) |
| **Project** | clincalc - open library of clinical calculators |
| **Classification** | PUBLIC (open-source project) |
| **Status** | DRAFT |
| **Version** | 0.1.9 |
| **Created Date** | 2026-07-03 |
| **Last Modified** | 2026-12-23 (engineering) |
| **Review Cycle** | Quarterly (recommended); on every material product change |
| **Next Review Date** | 2026-10-03 (overdue) |
| **Owner** | Marcus Baw, maintainer; clinical owner pending |
| **Reviewed By** | [PENDING - CSO] |
| **Approved By** | [PENDING - CSO sign-off in §6 below] |
| **Distribution** | Public (repository) |

## Revision History

| Version | Date | Author | Changes | Approved By | Approval Date |
|---|---|---|---|---|---|
| 0.1.0 | 2026-07-03 | ArcKit AI | Initial creation from `/arckit:uk-nhs-dcb0129` command | PENDING | PENDING |
| 0.1.1 | 2026-08-23 | Marcus Baw | Record PERC eligibility enforcement as evidence for C007 | PENDING | PENDING |
| 0.1.2 | 2026-08-30 | Marcus Baw | Record NYHA cardiac-disease context attestation and subjective-classification limitations | PENDING | PENDING |
| 0.1.3 | 2026-09-01 | Marcus Baw | Record controls for BAI's poor individual agreement and risk of being mistaken for direct body-composition measurement | PENDING | PENDING |
| 0.1.4 | 2026-09-09 | Marcus Baw | Record controls for FFMI's preliminary cohort maximum being mistaken for a diagnostic or biological threshold | PENDING | PENDING |
| 0.1.5 | 2026-09-11 | Marcus Baw | Record controls preventing muscle-quantity thresholds from being presented as a standalone sarcopenia diagnosis or exclusion | PENDING | PENDING |
| 0.1.6 | 2026-09-12 | Marcus Baw | Record controls preventing an exploratory protein-intake breakpoint and confidence interval from being presented as a validated target range, individual requirement, or safety ceiling | PENDING | PENDING |
| 0.1.7 | 2026-09-13 | Marcus Baw | Extend regression-estimate controls to Jackson-Pollock sex-specific measurements, model-error wording, technique limitations, and the 120 mm sum boundary | PENDING | PENDING |
| 0.1.8 | 2026-12-22 | Engineering draft | Reconcile evaluation scope, document H004, H013 and H014, distinguish tested controls from pending assurance | PENDING | PENDING |
| 0.1.9 | 2026-12-23 | Engineering draft | Record evidence for input shape, units, score and treatment labels and web build provenance | PENDING | PENDING |

---

## Local risk scoring scales

| Scale | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| **Severity** | Catastrophic | Major | Considerable | Significant | Minor |
| **Likelihood** | Very High | High | Medium | Low | Very Low |

**Risk levels**: `unacceptable` · `high` · `medium` · `low`
**Hazard status**: `open` · `mitigated` · `accepted` · `closed`

These historical ratings use 1 for the most severe or likely outcome. See the [plan and proposed risk criteria](SAFETY-PLAN.md#risk-scheme). No risk matrix or acceptance decision has been approved.

---

## 1. Intended Use

The [safety overview](../SAFETY.md) defines the current evaluation scope. This draft considers v0.6.1 and proposed corrections separately. No clinical deployment is approved.

### What this product is

A deterministic scoring engine with calculator-specific results, working, interpretations and references. The CLI, Python package, MCP server, REST API, desktop GUI and WASM playground use that engine. Interpretations and surface-specific summaries can introduce errors independently of the numerical result.

### What this product is not

- The pure engine (`default-features = false`) performs no I/O or patient lookup. These properties do not extend to its hosts.
- No result authorises diagnosis, discharge, prescribing or autonomous clinical action.
- Hosts collect the inputs. The engine cannot tell whether the caller assessed a finding or supplied a default.
- It does **not** claim to be exhaustive or to replace local clinical guidelines; where a local pathway differs from a calculator's source, the local pathway governs.

### Intended users

Developers, researchers, educators and clinicians evaluating the software.

### Intended patient population

Population is **calculator-specific** - each score defines its own indicated population in its primary source (e.g. an age band, a presenting condition, a care setting). The engine itself is population-agnostic; the intended population for any given result is that of the calculator invoked.

### Intended clinical context

Development, research, education and evaluation. Point-of-care use would require a separate intended-use decision, safety case and regulatory assessment.

---

## 2. Scope

### In scope for this safety case

- The correctness of each calculator's scoring logic against its cited primary source.
- The safe handling of inputs at the engine boundary (units, ranges, missing/optional predicates, wrong-shape data).
- Results, interpretations and working in the engine, `to_summary_text`, first-party form defaults, badges, editable summaries, preferences and host interfaces. Assessment of storage, access and transmission on these surfaces remains incomplete.
- Unambiguous identification and selection of the correct calculator.
- Traceability of every calculator to a current, cited clinical source (guideline-drift management).

### Out of scope for this safety case

- **Deployment-specific arrangements** - downstream integration, authentication, storage, transmission, display and recording require assessment by the responsible organisations. No DCB0160 deployment case is assumed.
- **Private REST testbed** - the hosted evaluation profile is for synthetic inputs only and is not an authorised clinical deployment. The API process does not enforce tester authentication; it relies on a private container network and the authenticating gateway. Check that unauthenticated requests cannot reach any hosted calculator, that bodies and results are neither logged nor cached, and that the revision under test matches the published source before enabling the route.
- **Authorisation of use outside the source population** - foreseeable misuse and eligibility errors remain in scope under H003.
- **The clinical decision itself** - the engine informs, it does not decide.

### Deployment assumptions

These are proposed controls for a future deployment. The deploying organisation must assess whether they are sufficient for its own workflow:

1. The host presents the result **together with** its interpretation and primary-source reference, and does not strip them (the engine supplies all three; the host must not discard them).
2. The engine's clipboard summary now carries the entered **inputs** and a `clincalc` version stamp alongside the result, interpretation, and reference (ENG-006.6, see H006); the host remains responsible for the durability of whatever record it pastes that summary into.
3. The host applies the correct **units** to numeric inputs as declared by each calculator's `input_schema()` and does not pass locally-scaled values without conversion (see H002).
4. The host distinguishes unknown from confirmed absent for both required and optional predicates (H004).
5. The host and its users treat outputs as **decision aids**, retaining clinical accountability for interpretation and action.
6. The host is responsible for **audit, identity, access control, and secure storage/transmission** of any result it retains.

---

## 3. Safety Argument

**G1 remains unproven.** Acceptable safety for clinical use has not been established. The following headings are assurance goals. The [hazard log](HAZARD-LOG.md) records open hazards and controls, including measures that are partial or proposed.

### G1.1 - Every calculator computes its score correctly against a cited primary source

Evidence:

- [Authoring rules](../AGENTS.md) require verification against the primary source. The FINDRISC boundary error demonstrates that this requirement alone cannot establish correctness (**C001**, **H001**).
- Tests include synthetic cases and some published or independently derived reference vectors. Complete independent coverage by calculator and cutoff is unverified (**C002, C018, C019**, **H001, H008**).

### G1.2 - Every shipped algorithm has recorded, re-checkable provenance

Evidence:

- Registry tests require `license()` with an HTTP(S) evidence URL. The earlier Braden link led to an unrelated paper despite passing this check (**C003**, **H001**).
- Authors must verify each reference and the version of the method it supports. Licence URL checks cannot verify these facts (**C016**, **H007**).

### G1.3 - Inputs are handled safely at the engine boundary

Evidence:

- `clincalc calc <name> --schema` exposes input types, descriptions and constraints. A numeric field alone cannot detect incorrect units (**C004**, **H002**).
- The [A/G tests](../src/calculators/response_tests.rs) check paired g/L and g/dL inputs against the [published calculation](https://doi.org/10.1371/journal.pone.0238421). The ratio is dimensionless. The [browser checks](../gui/tests/engine-form-regressions.py) verify concentration units on globulin in both the result and the copyable summary. Other unit conversions and host displays need independent review (**C006**, **H002, H006**).
- In v0.6.1, Serde read `[80]` as a request for an initial heparin calculation. Rejecting unknown keys did not prevent this. [Registry tests](../src/lib.rs) now check object requirements at `calculate` and `calculate_for`. [Synthetic cases](../src/calculators/response_tests.rs) include nested observations and objects misread as choices. Integrations that deserialise directly into a typed `Input` bypass these checks (**C005**, **H002, H003, H004, H014**).
- A pair of nulls could select pre-endoscopy Rockall or imply matching units for fractional excretion. The dispatch tests check top-level null handling against every schema. [Round-trip tests](../tests/inputs.rs) cover typed callers omitting optional fields. Omission can still select an inappropriate calculation (**C005**, **H002, H004**).
- A closed schema does not enforce numerical bounds in `compute()`. The [JSON regression tests](../src/calculators/response_tests.rs) exercise age limits that v0.6.1 allowed callers to exceed. Some calculators require additional context such as low pretest probability for PERC or a cardiac condition for NYHA. Coverage varies (**C007, C008**, **H003**).
- [Omission tests](../tests/inputs.rs) remove each top-level required key from the committed examples. In v0.6.1, omitting a documented temperature changed the Duke-ISCVID example from possible to rejected. The engine now requires the key, allowing explicit null for no valid documented measurement. Conditional requirements and inputs outside these examples need separate checks (**C010**, **H004**).
- The v0.6.1 pandas helper dropped missing values and absent mapped columns. Losing both observations for an ongoing heparin infusion could request an initial bolus. [Batch tests](../python/tests/test_bindings.py) check that missing cells and absent mapped columns fail. Selecting only weight still requests the initial calculation. The software cannot infer treatment phase from that input (**C010, C026**, **H004, H014**).
- Required JSON keys cannot prevent a host supplying false for unreviewed findings. Fourteen blank forms produced results on opening in v0.6.1. Confirmation covers those forms and ten more in the [interpretation review](interpretation-review.md). Other partial-input states need further work (**C009, C025**, **H004**).
- The [form-build engine review](engine-findings-review.md) records corrected scoring, input validation and interpretation defects with sources and residual limitations. The changes do not close H001, H002 or H008 or change the deployment status.

### G1.4 - Results carry interpretation and context

Evidence:

- `CalculationResponse` carries an `interpretation` and calculator-specific `working`. The Rust summary (`to_summary_text`) and CLI text and Markdown include the reference, supplied inputs and engine version. The result line includes the primary label and unit when provided. [Regression tests](../src/cli.rs) distinguish McIsaac from Centor and check initial, post-hold and other heparin rates. Hosts can still drop this context (**C013, C014**, **H006**).
- The README limits use to development, research, education and evaluation (**C015**, **H006**).
- A rate can be unsafe even if the arithmetic is correct. The heparin calculator now rejects incomplete adjustment pairs. Its form distinguishes post-hold rates. Parkland reports a historical estimate from injury. Neither tool checks treatment history, local protocols or an actual prescription (**C026**, **H014**).
- The [sodium change cases](../src/calculators/response_tests.rs) check a fall, zero and a rise around the rounding boundary. The form requires infusate potassium. The JSON interface still assumes zero when omitted. The result states the concentration used and gives no correction target or monitoring interval (**C018, C024**, **H004, H008, H013**).
- [Fractional excretion cases](../src/calculators/response_tests.rs) check exact cutoffs after unit conversion and preserve the reported band in copied results. The [review](interpretation-review.md) records why neither percentage establishes the cause of acute kidney injury. Callers can still omit a unit pair or mistake historical category names for diagnoses (**C006, C018, C024**, **H002, H008, H013**).
- Regression-derived estimates with poor individual agreement are explicitly labelled as estimates rather than measurements and retain later validation evidence in every interpretation. BAI requires a legacy-estimate context, accepts only the TARA external-validation cohort's age and measurement envelope, omits diagnostic cut-points, and warns that systematic review evidence found wide individual error and did not recommend it for adult body-fat determination. Jackson-Pollock accepts exactly the sex-specific sites and source age range, rejects three-site sums above the later-validated 120 mm boundary, distinguishes model standard error from individual accuracy, and states the technique and source-population limitations (**C020**, addressing **H009**).
- FFMI reports the Kouri male-athlete subgroup's observed maximum only as preliminary study context, emits no threshold classification or natural-limit flag, and explicitly states that the value is not diagnostic, a biological limit, or proof of steroid use, and does not establish interpretation in other populations (**C021**, addressing **H010**).
- SMI requires whole-body DXA-derived appendicular lean mass and contemporaneous measured height and weight in adults aged 65 or older, reports EWGSOP2 and FNIH classifications separately because they can disagree, avoids a "normal" or overall diagnostic label, and states that muscle quantity alone cannot diagnose or exclude sarcopenia (**C022**, addressing **H011**).
- Resistance-training protein intake requires an adult healthy, non-energy-restricted source-context attestation; reports the authors' prudent 2.2 g/kg/day amount separately from the exploratory breakpoint and its confidence interval; retains the weak model statistics and studied intake range; and states that the interval is not a target range and 2.2 g/kg/day is not a safety ceiling (**C023**, addressing **H012**).
- GUI summaries are separately authored and editable. The web summary records the deployed revision as well as the engine version. A local build may report only `local`. A version number alone cannot distinguish unreleased changes. Tests of selected summaries do not establish that all inputs and limitations survive editing or pasting (**H006**).

### G1.5 - The correct calculator is unambiguously identifiable

Evidence:

- Every calculator has a unique stable machine `name()`, a human `title()`, and a `description()`; the central tag taxonomy (`src/tags.rs`) and `clincalc list --tag` support unambiguous selection (**C011**, addressing **H005**).
- The docs catalogue (`docs/calculators.md`) and per-calculator reference disambiguate similarly-named scores, each stating its distinct indication (**C012**, **H005**).

### G1.6 - Calculators stay aligned with current clinical guidance

Evidence:

- Citations and version history support rechecking. Periodic clinical review is not operating (**C016, C017**, **H007**).

### G1.7 - Interpretations stay within the evidence

The [interpretation review](interpretation-review.md) documents counterexamples in v0.6.1 and selected regression controls. A low HEART total with raised troponin illustrates why arithmetic tests alone cannot support this goal. Cohort, endpoint, time horizon, exceptions, eligibility and guideline wording require separate verification across surfaces (**C024**, **H013**). Independent review is outstanding.

---

## 4. Evidence

### Testing strategy

- **Unit tests**: distinguish published examples, independent reference calculations and synthetic regressions (C002).
- **Registry tests** enforcing cross-cutting invariants - notably the mandatory, evidence-URL-bearing `license()` (C003).
- **Boundary tests** exercising banding cutoffs (C018/C019).
- CI gates on `cargo fmt --check`, `cargo clippy -D warnings`, and `cargo test` - the project does not merge red (`AGENTS.md`).

### Clinical validation

Clinical validation is outstanding. Software tests do not establish clinical validity, calibration, transportability to a different setting or the safety of any recommendation. Clinical reviewers must check the method, intended setting, population, claims and exceptions for each proposed use.

### Usability evidence (IEC 62366-1 alignment, if applicable)

Not yet performed. The Tauri desktop GUI (with paste-ready clipboard summary as its headline "soft-interoperability" feature) is the primary human-facing surface and is the natural subject of formative and summative usability evaluation - in particular around H005 (calculator selection) and H006 (result presentation and copy-paste). This is a recommended pre-deployment activity for the CSO to scope.

### Real-world performance monitoring

The [plan](SAFETY-PLAN.md) proposes incident triage and periodic source review. A surveillance process has yet to be established.

---

## 5. Residual Risk

### Residual risks awaiting review

The table includes historical medium estimates and hazards awaiting initial and residual assessment. Every hazard requires clinical review before deployment.

| H-ID | Residual Severity | Residual Likelihood | Residual Risk | Issues for review |
|---|---|---|---|---|
| H002 | 2 | 4 | medium | A caller can supply a plausible value in the wrong unit. |
| H004 | 2 | 4 | medium | A default can turn an unknown into a negative. Reassess after review of first-party forms and downstream capture. |
| H006 | 3 | 4 | medium | Summaries can be edited, truncated or copied out of context. Test the entire receiving workflow. |
| H013 | Pending | Pending | Pending | A correct score can carry unsafe advice. Rate initial and residual risks, including urgent false reassurance and downstream reuse. |
| H014 | Pending | Pending | Pending | A host could still omit both heparin observations or treat an interval average as a current rate. Review the complete workflow and prior treatment. |
| H009 | 3 | 4 | medium | BAI and Jackson-Pollock are constrained to evidence-supported input envelopes, rounded to one decimal place, and returned with prominent limitations. Jackson-Pollock also rejects mismatched sex-specific sites and sums above 120 mm. A user can still mistake an anthropometric estimate for measured body composition or overlook technique error. Neither output is a diagnosis or treatment rule; the residual risk requires CSO consideration before deployment. |
| H010 | 3 | 4 | medium | FFMI retains the source study's preliminary observed maximum as contextual evidence but removes the diagnostic-style threshold flag and "natural limit" language. A user can still overinterpret the contextual value as evidence of steroid use, so the residual risk requires CSO consideration before deployment. |
| H011 | 3 | 4 | medium | SMI constrains the source population and measurement method, reports the two threshold classifications separately, and states that muscle quantity alone cannot diagnose or exclude sarcopenia. A user can still overinterpret a below-cut-off result or ignore discordance, so the residual risk requires CSO consideration before deployment. |
| H012 | 3 | 4 | medium | The protein-intake calculator enforces the studied adult context and distinguishes the source-authored prudent amount from the uncertain breakpoint, but a user can still treat a population estimate as an individual prescription or overlook a condition requiring dietetic assessment. The residual risk requires CSO consideration before deployment. |

H001, H003, H005, H007 and H008 retain historical `low` estimates. Reassess against the new findings and incomplete controls.

### Overall residual risk position

No residual risks have been accepted. All hazards are open. Clinical judgement, applicable deployment evidence and documented decisions remain outstanding.

---

## 6. CSO Sign-off

| Field | Value |
|---|---|
| **CSO Name** | [PENDING] |
| **Registration** | [GMC / NMC / HCPC / GPhC number - PENDING] |
| **Date** | [PENDING] |
| **Statement** | Pending CSO decision and rationale |
| **Signature** | [PENDING] |

---

## External References

| Doc ID | Title | Source | Used in |
|---|---|---|---|
| DCB0129 | Clinical Risk Management: its Application in the Manufacture of Health IT Systems | NHS England | This document, throughout |
| DCB0160 | Clinical Risk Management: its Application in the Deployment and Use of Health IT Systems | NHS England | §2 (scope boundary, deployment assumptions) |
| SAFETY-MD-SPEC | SAFETY.md 2.0.0-draft.2 | [OHTF](https://github.com/ohtf/SAFETY.md/blob/7f1f3ed3d486ddd5a1f5ae1a84e13b6b45111043/spec/specification.md) | Working reference for document structure and hazard log |
| ISO-14971 | Application of risk management to medical devices | BSI | §1, §3, §5 (cross-reference if calculators are classified as devices) |
| IEC-62304 | Medical-device software lifecycle processes | BSI | §1, §4 (cross-reference if classified as a device) |
| IEC-62366-1 | Application of usability engineering to medical devices | BSI | §3 G1.4/G1.5, §4 |
| MHRA-SaMD | Software and AI as a Medical Device - MHRA guidance | MHRA | §1, §2 (classification of clinical calculators - run `/arckit:uk-mdr-classification`) |
| clincalc-AGENTS | [Engineering and verification requirements](../AGENTS.md) | This repository | §3, §4 (C001, C002 provenance) |
