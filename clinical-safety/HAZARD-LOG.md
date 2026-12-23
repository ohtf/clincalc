---
risk-scheme: "./SAFETY-PLAN.md#risk-scheme"
hazards:
  - id: H001
    description: "Incorrect scoring logic - a calculator's compute() diverges from its cited primary-source algorithm and returns a wrong score"
    cause: "Transcription error implementing the published algorithm; mis-weighted predicate; incorrect banding boundary; algorithm reverse-engineered from a third-party implementation rather than the primary publication"
    effect: "A clinician acts on a numerically wrong score, potentially over- or under-estimating clinical risk (e.g. an incorrect stroke, bleeding, sepsis, or triage banding)"
    severity: 2
    likelihood: 3
    risk: high
    controls:
      - C001
      - C002
      - C003
    residual-severity: 2
    residual-likelihood: 5
    residual-risk: low
    status: open
    cso-reviewed: false
    date-raised: "2026-07-03"
    date-closed:
  - id: H002
    description: "Input unit or scale mismatch - a value is supplied in a different unit from the one the calculator expects and is scored on the raw number"
    cause: "Ambiguous or unnamed measurements at the library boundary (e.g. creatinine µmol/L vs mg/dL, glucose mmol/L vs mg/dL, weight kg vs lb, age years vs months); caller passes a value in local units; schema unit not read"
    effect: "A physiologically valid but unit-wrong value produces a confident, wrong score with no error raised"
    severity: 2
    likelihood: 3
    risk: high
    controls:
      - C004
      - C005
      - C006
    residual-severity: 2
    residual-likelihood: 4
    residual-risk: medium
    status: open
    cso-reviewed: false
    date-raised: "2026-07-03"
    date-closed:
  - id: H003
    description: "Out-of-range, physiologically implausible, or out-of-population input accepted and scored"
    cause: "compute() does not range-check a numeric input or enforce a required administration context; an implausible value (negative age, systolic BP of 900, impossible lab value) or an ineligible patient/recall period is treated as valid"
    effect: "A nonsensical or out-of-population input yields a plausible-looking score instead of an explicit error, masking a data-entry or administration mistake upstream"
    severity: 3
    likelihood: 3
    risk: medium
    controls:
      - C005
      - C007
      - C008
    residual-severity: 3
    residual-likelihood: 5
    residual-risk: low
    status: open
    cso-reviewed: false
    date-raised: "2026-07-03"
    date-closed:
  - id: H004
    description: "An unassessed finding is treated as absent or zero"
    cause: "An untouched form or a deserialisation default supplies false for an unknown finding. An array can assign observations by position. A null can silently select a default or an object with a null value can be read as a named choice."
    effect: "A plausible result or recommendation prompts inappropriate reassurance, imaging or treatment"
    severity: 2
    likelihood: 3
    risk: high
    controls:
      - C005
      - C009
      - C010
      - C025
    residual-severity: 2
    residual-likelihood: 4
    residual-risk: medium
    status: open
    cso-reviewed: false
    date-raised: "2026-07-03"
    date-closed:
  - id: H005
    description: "Wrong calculator selected - identity confusion between similarly-named or similarly-scoped scores"
    cause: "Two clinically distinct scores share a name stem or abbreviation (e.g. Wells DVT vs Wells PE, CURB-65 vs CRB-65, CHADS2 vs CHA2DS2-VASc); caller invokes the wrong machine name or picks the wrong entry in a list"
    effect: "A valid score for the wrong instrument is returned and mistaken for the intended one"
    severity: 2
    likelihood: 4
    risk: medium
    controls:
      - C011
      - C012
    residual-severity: 2
    residual-likelihood: 5
    residual-risk: low
    status: open
    cso-reviewed: false
    date-raised: "2026-07-03"
    date-closed:
  - id: H006
    description: "Naked result - a score is copied via the copy-paste / clipboard feature without its interpretation, provenance, or the inputs that produced it"
    cause: "A heading can omit units, misidentify the score or hide a treatment phase. A user or host can edit or truncate the summary. Unreleased revisions can share a version number. Reformatting saved results can attach the version of a different build."
    effect: "A result is trusted out of context - the reader cannot see which inputs produced it, whether it is current, or that it is a decision aid rather than a decision"
    severity: 3
    likelihood: 3
    risk: medium
    controls:
      - C006
      - C013
      - C014
      - C015
    residual-severity: 3
    residual-likelihood: 4
    residual-risk: medium
    status: open
    cso-reviewed: false
    date-raised: "2026-07-03"
    date-closed:
  - id: H007
    description: "Guideline drift - the published guideline underlying a calculator is updated, retracted, or superseded and the engine still computes the old algorithm"
    cause: "A clinical body revises the score or its thresholds; the calculator is not updated; no review cadence links the code to the evolving source"
    effect: "The engine returns a score that no longer reflects current clinical guidance"
    severity: 2
    likelihood: 4
    risk: medium
    controls:
      - C016
      - C017
    residual-severity: 2
    residual-likelihood: 5
    residual-risk: low
    status: open
    cso-reviewed: false
    date-raised: "2026-07-03"
    date-closed:
  - id: H008
    description: "Rounding or boundary error at a clinical decision threshold"
    cause: "Floating-point rounding or an off-by-one at a banding cutoff flips the result across a decision boundary (e.g. a score that should be low-risk lands one band higher, or vice versa)"
    effect: "A patient is placed in the wrong risk band precisely at the threshold that changes clinical management"
    severity: 2
    likelihood: 4
    risk: medium
    controls:
      - C018
      - C019
    residual-severity: 2
    residual-likelihood: 5
    residual-risk: low
    status: open
    cso-reviewed: false
    date-raised: "2026-07-03"
    date-closed:
  - id: H009
    description: "Model estimate mistaken for a direct measurement despite poor individual agreement"
    cause: "A regression-derived anthropometric estimate is displayed as a percentage without prominent evidence limitations; cohort-level correlation is mistaken for individual accuracy"
    effect: "A clinician or patient treats a biased estimate as measured body composition and uses it to classify health status or guide treatment"
    severity: 3
    likelihood: 3
    risk: medium
    controls:
      - C013
      - C015
      - C020
    residual-severity: 3
    residual-likelihood: 4
    residual-risk: medium
    status: open
    cso-reviewed: false
    date-raised: "2026-09-01"
    date-closed:
  - id: H010
    description: "Preliminary cohort maximum mistaken for a diagnostic or biological threshold"
    cause: "A value observed at the upper end of a small source-study subgroup is labelled as a natural limit or emitted as a threshold flag without the publication's preliminary-evidence caveat"
    effect: "A clinician or patient may infer anabolic-androgenic steroid use, make an unsupported accusation, or treat the value as an established biological boundary"
    severity: 3
    likelihood: 3
    risk: medium
    controls:
      - C013
      - C015
      - C021
    residual-severity: 3
    residual-likelihood: 4
    residual-risk: medium
    status: open
    cso-reviewed: false
    date-raised: "2026-09-09"
    date-closed:
  - id: H011
    description: "Muscle-quantity threshold classification mistaken for a standalone sarcopenia diagnosis or exclusion"
    cause: "An EWGSOP2 SMI or FNIH ALM/BMI threshold is presented without its measurement, population, and diagnostic-context limitations; discordant classifications are collapsed into one overall label"
    effect: "A clinician or patient may diagnose or exclude sarcopenia from muscle quantity alone, or act on a threshold derived using a non-equivalent measurement method or population"
    severity: 3
    likelihood: 3
    risk: medium
    controls:
      - C013
      - C015
      - C022
    residual-severity: 3
    residual-likelihood: 4
    residual-risk: medium
    status: open
    cso-reviewed: false
    date-raised: "2026-09-11"
    date-closed:
  - id: H012
    description: "Exploratory protein-intake breakpoint mistaken for a validated target range, individual requirement, or safety ceiling"
    cause: "A meta-regression breakpoint confidence interval is presented as a 1.6-2.2 g/kg/day prescription range; source-population exclusions and weak exploratory model statistics are omitted"
    effect: "A user may overprescribe protein, infer safety above or below an unsupported threshold, or apply the estimate during energy restriction or in renal, hepatic, paediatric, pregnancy, eating-disorder, or serious-illness contexts requiring individual assessment"
    severity: 3
    likelihood: 3
    risk: medium
    controls:
      - C003
      - C007
      - C013
      - C023
    residual-severity: 3
    residual-likelihood: 4
    residual-risk: medium
    status: open
    cso-reviewed: false
    date-raised: "2026-09-12"
    date-closed:
  - id: H013
    description: "A correct score carries an unsupported clinical interpretation or action"
    cause: "A cohort estimate becomes an individual prognosis, or an incomplete rule is presented as a current pathway. A badge or edited summary can lose important qualifications."
    effect: "False reassurance, missed urgent assessment, inappropriate discharge, unnecessary imaging or inappropriate treatment may cause serious harm or death"
    severity: null
    likelihood: null
    risk: null
    controls: [C013, C016, C017, C024]
    residual-severity: null
    residual-likelihood: null
    residual-risk: null
    status: open
    cso-reviewed: false
    date-raised: "2026-12-22"
    date-closed:
    owner: "Maintainer (engineering); CSO appointment pending"
    evidence: "./interpretation-review.md"
  - id: H014
    description: "A dose or rate is applied in the wrong treatment phase"
    cause: "Unnamed or incomplete adjustment inputs trigger an initial dose. A host can drop both observations when cells are empty or column names are wrong. A copied rate can lose the required hold, timing or prior treatment context."
    effect: "Repeat heparin bolus, premature restart or excess fluid administration could cause major bleeding, fluid overload or death"
    severity: null
    likelihood: null
    risk: null
    controls: [C005, C007, C010, C013, C014, C024, C026]
    residual-severity: null
    residual-likelihood: null
    residual-risk: null
    status: open
    cso-reviewed: false
    date-raised: "2026-12-22"
    date-closed:
    owner: "Maintainer (engineering); CSO appointment pending"
    evidence: "./interpretation-review.md"

controls:
  - id: C001
    description: "Authoring rules require primary-source implementation and verification. Complete independent verification remains outstanding."
  - id: C002
    description: "Regression tests use published examples where available, independently derived expectations and synthetic cases. Complete coverage by published examples has not been established."
  - id: C003
    description: "A registry test checks for a licence and HTTP(S) evidence URL. Reviewers must verify the destination, rights and applicability separately."
  - id: C004
    description: "The CLI and hosts expose JSON Schema types, descriptions and constraints. Units may be encoded in names or prose."
  - id: C005
    description: "JSON dispatch requires named objects and rejects object encodings of string choices. Registry tests check top-level nullability, object positions and unknown keys on closed schemas. Direct Serde deserialisation bypasses the shape checks. Other schema constraints require separate verification."
  - id: C006
    description: "Review input and result units against sources. Tests cover selected conversions and displays, including concentration units for globulin and a dimensionless A/G ratio. Complete coverage has yet to be checked."
  - id: C007
    description: "Range and eligibility checks vary by calculator. Examples include age limits, PERC pretest probability and NYHA cardiac disease. Check schema limits against runtime behaviour."
  - id: C008
    description: "Enumerations and booleans constrain values. Numeric bounds vary by schema and need separate runtime enforcement."
  - id: C009
    description: "Governed definitions document selected predicates. A required boolean alone cannot distinguish an unreviewed default from a confirmed negative."
  - id: C010
    description: "Reject a missing required observation even when its value can be null. Tests remove each top-level required field from the committed JSON examples. Python batch checks selected cells and mapped columns before dispatch. Other calculators and conditional requirements need separate checks."
  - id: C011
    description: "Every calculator has a unique, stable machine name(), a human title(), and a one-line description(); the central tag taxonomy (src/tags.rs) and `clincalc list --tag` support unambiguous selection."
  - id: C012
    description: "The docs catalogue (docs/calculators.md) and per-calculator reference disambiguate similarly-named scores, each stating its distinct indication and primary source."
  - id: C013
    description: "CalculationResponse carries an interpretation and calculator-specific working. Hosts can still discard these or display the result in isolation."
  - id: C014
    description: "The Rust summary and CLI text/Markdown carry the reference, entered inputs, engine version and any supplied result label and unit. Editable GUI summaries include the reference and version. Web summaries also carry the build revision or local if unknown. A version alone cannot distinguish unreleased changes."
  - id: C015
    description: "The README limits use to development, research, education and evaluation and warns against sole reliance for individual care."
  - id: C016
    description: "Check algorithm references against primary publications. A licence evidence URL does not establish the accuracy or currency of clinical claims."
  - id: C017
    description: "Version history tracks changes. Periodic CSO-led guideline review is proposed and not yet operating."
  - id: C018
    description: "Boundary tests exercise selected cutoffs, including cases where display rounding could change the apparent band."
  - id: C019
    description: "Use integer points where appropriate and test both sides of thresholds. Complete cutoff coverage remains unverified."
  - id: C020
    description: "Regression-derived estimates with poor individual agreement are labelled as estimates rather than measurements, retain later validation evidence in every interpretation, exclude unsupported diagnostic cut-points, and constrain inputs to an evidence-supported validation envelope. Jackson-Pollock additionally requires exactly the sex-specific measurement sites and rejects three-site sums above the later-validated 120 mm boundary."
  - id: C021
    description: "FFMI reports the Kouri male-athlete subgroup's observed maximum only as preliminary study context, does not emit a threshold classification or natural-limit flag, and states that the value is not diagnostic, a biological limit, or proof of steroid use."
  - id: C022
    description: "Skeletal Muscle Mass Index requires age of at least 65 years and whole-body DXA-derived appendicular lean mass with contemporaneous measured height and weight; reports EWGSOP2 and FNIH threshold classifications separately without a normal or overall diagnostic label; and states that muscle quantity alone cannot diagnose or exclude sarcopenia."
  - id: C023
    description: "Resistance-training protein intake requires an adult healthy, non-energy-restricted source-context attestation; reports the authors' prudent 2.2 g/kg/day amount separately from the exploratory 1.62 g/kg/day breakpoint and full confidence interval; retains p value, R-squared, studied intake range, and population limits; and states that the confidence interval is not a target range and 2.2 g/kg/day is not a safety ceiling."
  - id: C024
    description: "Check interpretation, working, form, summary and catalogue against source population, endpoint, time horizon, exceptions and guideline version. Partial evidence in interpretation-review.md. Independent clinical review outstanding."
  - id: C025
    description: "Withhold results and copyable text until explicit review on affected forms. Invalidate review on edits and reset. Other hosts and partially completed forms still need assessment."
  - id: C026
    description: "Require paired heparin adjustment observations and reject missing cells in Python batches. Distinguish hold and bolus context and label historical burn estimates from injury. Hosts must separately establish phase, prior treatment and local protocol. Workflow review outstanding."
---

# Hazard Log - clincalc

> **Template Origin**: Community | **ArcKit Version**: arckit-uk-nhs 5.0.3 | **Command**: `/arckit:uk-nhs-dcb0129` | **Filename**: `HAZARD-LOG.md` (DCB0129 manufacturer)

## Document Control

| Field | Value |
|---|---|
| **Document ID** | `HAZARD-LOG.md` (Marcus Baw SAFETY.md spec convention; no ARC- prefix) |
| **Document Type** | Hazard Log (DCB0129 manufacturer) |
| **Project** | clincalc - open library of clinical calculators |
| **Classification** | PUBLIC (open-source project) |
| **Status** | DRAFT |
| **Version** | 0.1.8 |
| **Created Date** | 2026-07-03 |
| **Last Modified** | 2026-12-23 (engineering) |
| **Review Cycle** | Monthly (hazard logs are *living* documents) |
| **Next Review Date** | 2026-09-30 (overdue) |
| **Owner** | Marcus Baw, maintainer (engineering follow-up for all hazards); clinical ownership pending |
| **Reviewed By** | [PENDING - CSO] |
| **Approved By** | [PENDING - CSO] |
| **Distribution** | Public (repository) |

## Local risk scoring scales

- **Severity**: `1` Catastrophic | `2` Major | `3` Considerable | `4` Significant | `5` Minor
- **Likelihood**: `1` Very High | `2` High | `3` Medium | `4` Low | `5` Very Low
- **Risk level**: `unacceptable` | `high` | `medium` | `low`
- **Status**: `open` | `mitigated` | `accepted` | `closed`

**1 is worst on both axes.** See the [local scheme](SAFETY-PLAN.md#risk-scheme). H001-H012 retain the original draft ratings, including H004 whose scope has expanded. All require reassessment. Null ratings for H013 and H014 mean pending clinical assessment. No rating has been accepted. Controls include proposed and partial measures. See [engineering evidence](engine-findings-review.md) and [interpretation review](interpretation-review.md).

---

## Hazards

*Rendered from the structured YAML at the top of this file. Keep in sync - edit YAML first, then re-render this table.*

| ID | Description | Sev | Like | Risk | Controls | Residual Risk | Status |
|---|---|---|---|---|---|---|---|
| H001 | Incorrect scoring logic vs cited primary source | 2 | 3 | HIGH | C001, C002, C003 | LOW | Open |
| H002 | Input unit / scale mismatch scored on raw number | 2 | 3 | HIGH | C004, C005, C006 | MEDIUM | Open |
| H003 | Out-of-range / implausible / out-of-population input accepted and scored | 3 | 3 | MEDIUM | C005, C007, C008 | LOW | Open |
| H004 | Unassessed finding treated as absent or zero | 2 | 3 | HIGH | C005, C009, C010, C025 | MEDIUM | Open |
| H005 | Wrong calculator selected (identity confusion) | 2 | 4 | MEDIUM | C011, C012 | LOW | Open |
| H006 | Naked result copied without interpretation / inputs | 3 | 3 | MEDIUM | C006, C013, C014, C015 | MEDIUM | Open |
| H007 | Guideline drift - engine computes superseded algorithm | 2 | 4 | MEDIUM | C016, C017 | LOW | Open |
| H008 | Rounding / boundary error at a decision threshold | 2 | 4 | MEDIUM | C018, C019 | LOW | Open |
| H009 | Model estimate mistaken for a direct measurement despite poor individual agreement | 3 | 3 | MEDIUM | C013, C015, C020 | MEDIUM | Open |
| H010 | Preliminary cohort maximum mistaken for a diagnostic or biological threshold | 3 | 3 | MEDIUM | C013, C015, C021 | MEDIUM | Open |
| H011 | Muscle-quantity threshold classification mistaken for a standalone sarcopenia diagnosis or exclusion | 3 | 3 | MEDIUM | C013, C015, C022 | MEDIUM | Open |
| H012 | Exploratory protein-intake breakpoint mistaken for a validated target range, individual requirement, or safety ceiling | 3 | 3 | MEDIUM | C003, C007, C013, C023 | MEDIUM | Open |
| H013 | Correct score with unsupported interpretation or action | Pending | Pending | Pending | C013, C016, C017, C024 | Pending | Open |
| H014 | Dose or rate applied in the wrong treatment phase | Pending | Pending | Pending | C005, C007, C010, C013, C014, C024, C026 | Pending | Open |

## Controls

| ID | Description |
|---|---|
| C001 | Primary-source implementation and verification required; independent coverage incomplete |
| C002 | Published, independently derived and synthetic cases; coverage by published examples unverified |
| C003 | `license()` mandatory with http(s) evidence URL; registry test rejects calculators lacking it |
| C004 | JSON Schema types, descriptions and constraints; units may be in names or prose |
| C005 | [JSON dispatch](../src/calculators/mod.rs) checks named objects and choice representations. [Registry tests](../src/lib.rs) check top-level nullability, object positions and unknown keys. Direct Serde calls bypass the shape checks. |
| C006 | Verify units against sources. [A/G cases](../src/calculators/response_tests.rs) cover g/L, g/dL and the dimensionless ratio. Other conversions and displays need review. |
| C007 | Calculator-specific limits and context checks, including PERC and NYHA; verify schema and runtime behaviour |
| C008 | Enum and boolean constraints; numeric bounds vary and need runtime checks |
| C009 | Definitions for selected predicates; booleans cannot establish that a finding was assessed |
| C010 | [Omission tests](../tests/inputs.rs) check top-level required keys. [Duke-ISCVID](../src/calculators/duke_iscvid.rs) distinguishes omitted temperature from explicit null. [Python tests](../python/tests/test_bindings.py) cover missing cells and mapped columns. |
| C011 | Unique stable `name()`/`title()`/`description()`; central tag taxonomy (`tags.rs`); `clincalc list --tag` |
| C012 | Docs catalogue (`docs/calculators.md`) + per-calculator reference disambiguate similar scores |
| C013 | `CalculationResponse.interpretation` + `working` returned with every numeric `result` |
| C014 | Rust summary and CLI: reference, inputs, version and any supplied label and unit. Editable GUI summary: reference and version. Web summary: build revision or `local` if unknown. |
| C015 | README limits use to development, research, education and evaluation |
| C016 | Check algorithm references independently of licence evidence |
| C017 | Version history; periodic CSO-led guideline review pending |
| C018 | Selected boundary and display rounding tests |
| C019 | Integer points where appropriate; coverage of both sides of every cutoff unverified |
| C020 | Poor-agreement regression outputs are labelled as estimates, carry later validation limitations, omit unsupported diagnostic cut-points, and use evidence-supported input envelopes; Jackson-Pollock requires exact sex-specific sites and a three-site sum <=120 mm |
| C021 | FFMI retains the Kouri male-athlete subgroup's observed maximum only as preliminary study context, emits no threshold classification or natural-limit flag, and states that it is not diagnostic, a biological limit, or proof of steroid use |
| C022 | SMI requires age >=65, whole-body DXA ALM, and contemporaneous measured height/weight; reports EWGSOP2 and FNIH classifications separately without a normal or overall diagnostic label; states that muscle quantity alone cannot diagnose or exclude sarcopenia |
| C023 | Protein intake requires an adult healthy, non-energy-restricted source-context attestation; separates the prudent 2.2 g/kg/day amount from the uncertain breakpoint; retains model and population limits; states that the CI is not a target range and 2.2 is not a safety ceiling |
| C024 | Review claims and exceptions across engine and surfaces against sources; partial coverage |
| C025 | Require explicit review on affected forms and invalidate confirmation after changes or reset |
| C026 | Check heparin adjustment pairs, including missing cells in batches, and display treatment context. Distinguish historical burn estimates from current rates. |

---

## Hazards outside the pure engine

The `clincalc` engine (with `default-features = false`) is a **strict leaf** - pure, stateless, no I/O, no clocks, no randomness, no global state, no persistence, no network. Several hazards common to NHS digital-health products therefore do **not** arise in the manufacturer scope of this engine and are recorded here so their absence is a documented judgement, not an omission:

- **Wrong-patient / identity matching** - the engine holds no patient identity and performs no record lookup; it computes from anonymous inputs supplied by the caller.
- **Stale clinical data / cache-sync failure** - the engine has no cache, no persistence, and no data of its own; each call is a pure function of its inputs.
- **Authorisation bypass / confidentiality breach** - the engine stores and transmits no patient data and has no access-control surface.
- **Missing audit trail** - `to_summary_text()` is deliberately timestamp-free and the engine keeps no log; audit is the responsibility of the recording host (e.g. GitEHR).
- **Data-integrity loss on write** - the engine performs no writes.

These hazards require assessment for first-party interfaces as well as downstream applications that collect, display, store or transmit results. A deployment assessment cannot substitute for review of the supplied software. See [case scope](SAFETY-CASE.md#2-scope).

---

## How to extend this hazard log

- Add new hazards to the `hazards:` array in the YAML frontmatter
- Add new controls to the `controls:` array
- Re-render the Markdown tables below the frontmatter
- Have the CSO review each new hazard before flipping `cso-reviewed: true`
- Move hazards through statuses (`open` → `mitigated` → `closed`) as controls are evidenced
- Record every acceptance and its rationale in `SAFETY-CASE.md` §5

---

## Important

This initial register needs clinical review by calculator and surface, especially for anticoagulation, triage, sepsis and dosing. Record additional hazards separately where a shared entry would conceal different harms or controls.

---

See the [root overview](../SAFETY.md) for the current specification reference and missing assurance work.
