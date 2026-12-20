# Engine findings from the web and desktop form build

The review distinguished scoring defects from unsupported interpretations, input errors, missing audit detail and UI-only enhancements. Guardrails described below are entry checks, not claims about validation populations. All examples and tests use synthetic inputs.

| Finding | Disposition and evidence |
| --- | --- |
| Altered pasted values (H002, H003) | The previous number control changed `<10` to `10`, `-4` to `4` in a non-negative field and `1e2` to `12`. The shared field now validates the full entry before conversion. `numeric_entry` in `gui/tests/engine-form-regressions.py` exercises clipboard paste, correction, optional fields and reset. `navigation` checks that an unknown calculator link cannot produce an unrelated default score. |
| Changing a measurement's meaning (H002) | Switching a unit or DAS28 marker clears dependent values in the same event. This includes changing the preselected µmol/L default in UKELD. Selecting a previously unspecified unit labels the entered number. The form cannot infer whether that first choice was correct. The synthetic browser tests check paired samples, pressure and linked settings. |
| Contradictory diabetes indicators (H003) | [QRISK3](https://pmc.ncbi.nlm.nih.gov/articles/PMC5441081/) describes a single three-way predictor. [QFracture-2012, tables 3 and 4](https://doi.org/10.1136/bmj.e3427) compares both types with no diabetes. The forms require one explicit choice. The Rust calculators and schemas retain the two required boolean fields and reject both true, which would otherwise combine two sets of coefficients. No coefficients changed. |
| Clipboard provenance (H006) | The GUI adds the engine version, calculator name and reference to the editable preview. An independent JSON run cannot replace it. Recalculation separates an edited draft from the current summary and disables the copy button until the previous draft is discarded. Users can still edit text or copy a selection manually. `independent_json_and_summary` in the browser suite checks the copied text, draft invalidation and reset. |
| Charlson age adjustment and field wording | Ages 50–59 score 1, 60–69 score 2, and so on. A regression test covers decade boundaries and the worked example of age 60 with a comorbidity score of 3 yielding 5 ([Charlson 1994, p. 1246](https://www.publichealth.it/wp-content/uploads/2020/05/3.-Validation-of-a-combined-comorbidity-index.pdf)). `working` records whether adjustment was selected. Removed the conflicting renal-stage and HIV wording; the existing asserted predicates remain. |
| CHALICE | Under 16 only; reject contradictory GCS flags. The form limits age to 0–15 completed years. The test covers the upper boundary and both age branches ([Dunning et al.](https://pmc.ncbi.nlm.nih.gov/articles/PMC2082967/)). |
| Bishop | Keep favourable cervix at ≥8 and the NICE induction-method cutoff at >6 separate. Scores 6, 7 and 8 are tested and component points are returned ([NICE NG207](https://www.nice.org.uk/guidance/ng207/chapter/recommendations)). |
| Familial hypercholesterolaemia | DLCN takes the highest-scoring criterion per group. Personal and family tendon xanthomata are distinguished. If a legacy request asserts xanthomata without saying whether the patient has them, the engine rejects it instead of awarding six points by assumption. Simon Broome can classify on qualifying DNA evidence alone. The shared form asks about confirmed causative DNA once; both wire fields remain available. The existing `above8_5` slug still includes 8.5 mmol/L, as in [ESC/EAS Table 12](https://doi.org/10.1093/eurheartj/ehz455), rather than the printed `>8.5` in [Nordestgaard Table 1](https://pmc.ncbi.nlm.nih.gov/articles/PMC3844152/table/EHT273TB1/). [NICE CG71 Appendix F](https://www.nice.org.uk/guidance/cg71/evidence/full-guideline-appendix-f-pdf-241917811) provides the Simon Broome definitions. |
| FENa and FEUrea | Forms require the reported unit for each creatinine value, and for each urea or urea nitrogen value in FEUrea. The engine converts explicitly declared pairs; a partial declaration fails. The old four-number contract still means each pair is already in matching units. Results above 100% keep the numeric estimate but withhold clinical classification and prompt a unit/sample check; this is not a physiological claim that FEUrea cannot exceed 100%. No check can infer units or catch all errors in legacy requests (H002). |
| QFracture | Engine and form reject inputs outside 50–250 cm or 20–500 kg, matching the broad adult BMI entry checks in this library. These are not [QFracture-2012](https://www.bmj.com/content/344/bmj.e3427.full) derivation limits; the model and coefficients are unchanged. |
| EuroSCORE II and ASCVD | Removed uncited EuroSCORE II labels; retained its predicted mortality. ASCVD keeps the 2013 Pooled Cohort Equations and names the [2018 AHA/ACC guideline](https://doi.org/10.1161/CIR.0000000000000625) as the source of its interpretive bands. |
| HAS-BLED | `elderly_over_65` remains an explicit predicate with a strict `>65` definition. It is a supported input shape, not a scoring defect; the calculator does not require a date of birth or infer the assertion. |
| MAP, Lund–Browder and QTc | Consistent rounding across response fields and prose. MAP compares the unrounded value and shows extra digits when one decimal would round a below-target value to 65.0 mmHg. Lund–Browder names Parkland's actual `burn_tbsa_percent` field. QTc tests the Hodges half-millisecond case. |
| PSI/PORT, shock index, maximum heart rate, Canadian C-spine, Binet and protein target | Corrected sentence case, nested parentheses, wire-field names and raw booleans in interpretation. Wells DVT documentation now describes only its implemented NICE two-level interpretation. |
| Numeric validation | PESI, serum osmolality and shock index enforce the ranges already advertised by their schemas. GRACE 1.0 accepts adults with positive measured heart rate and systolic BP; arrest remains its separate predictor. The Duke-ISCVID temperature check rejects likely Fahrenheit entry, preserves 46 °C and leaves the fever criterion strictly >38 °C. APACHE II's schema describes the variables, oxygenation branches and chronic-health eligibility and reflects explicit measurement guardrails. Corrected calcium rejects a common mg/dL-as-mmol/L error and advertises albumin ranges. |
| Unit discovery | A/G ratio, BUN/creatinine, HbA1c/eAG and transferrin saturation advertise the same per-unit ranges the engine applies. Corrected sodium documents its exact mg/dL conversion and the accepted range at two decimal places. Winters' formula and A–a gradient accept explicitly named kPa alternatives, without changing the mmHg output. Calvert AUC and GFR have unit metadata. |
| Gestational age | A regular cycle-length adjustment now shifts both gestational dating and estimated due date, so the adjusted due date is at 40 weeks. The schema distinguishes the [cycle-length correction](https://www.merckmanuals.com/professional/pediatrics/perinatal-problems/gestational-age) from [ACOG's clinical dating guidance](https://www.acog.org/clinical/guidance/committee-opinion/2017/05/methods-for-estimating-the-due-date/). A reference before the adjusted start is rejected; prose uses singular days and weeks correctly. |
| AUDIT and EPDS | AUDIT uses the [WHO 2001 Box 10 self-report form](https://iris.who.int/server/api/core/bitstreams/c57d9855-5450-4c46-84b1-c88a6df4192c/content), not a mixture of interview and self-report versions. The schema includes the score keys and disallows 1 or 3 for items 9 and 10. EPDS has conflicting reproduction notices; [CamCOPS records that the Royal College did not permit software embedding](https://camcops.readthedocs.io/en/stable/tasks/epds.html#intellectual-property-rights). Keep scoring and the item 10 flag, but use an authorised external form and do not redistribute item or answer wording. |
| Structured working | Added Ottawa Knee's decision, daily Holliday–Segar volume, ideal weight, HbA1c/eAG in mmol/L, component points for FINDRISC, APACHE II and Braden, heparin bolus and adjustment fields, and bands for Barthel, anion gap and waist-to-height ratio. Barthel no longer parses prose. BASDAI schema specifies the response anchors. Removed the unreachable 4AT branch without changing scoring. |
| Body composition | Removed category labels not evidenced by the Navy circumference equations. The estimate must be within 0–100%; no arbitrary measurement ceilings were added. WHR uses a readable display without rounding up across its cut-off and preserves numeric precision. RFM already formats prose at one decimal; its raw numeric output is intentional. `Male`/`Female` remain the existing ideal-body-weight wire values. |
| Proposed caps | No therapeutic fluid cap was added to Holliday–Segar, and no new cut-offs were invented for Khorana or ISTH overt DIC. These formulas and scores use open-ended upper bands; local treatment limits are separate. |
| GUI-only findings | Horizontal choices, boolean/object response types and the IPSS typecheck were resolved in the form deployment. The generic smoke inputs for ARDSnet, Jackson–Pollock and US Navy body fat intentionally fail their cross-field checks. The exclusive-minimum field improvement is [ENG-016.1](../spec/roadmap.md#eng-016-form-number-bounds). |

## Compatibility

The affected calculators keep their names. Older JSON requests remain valid unless the inputs are now rejected for scope, plausibility or ambiguity. Typed Rust callers constructing `FenaInput`, `FeureaInput` or `FamilialHypercholesterolaemiaInput` with struct literals must initialise the added optional fields. New `working` fields are additive; both the FENa/FEUrea string results and the blood-gas mmHg result units are retained.

## Reproduce the checks

Run `s/test` for the Rust gate across feature sets. Build the evaluation playground with `s/web-build` and run `python3 gui/tests/engine-form-regressions.py gui/dist-web` with Python Playwright and Chromium installed. The browser cases exercise the mixed-unit requests, MAP display at the threshold, a kPa blood gas, and the EPDS position-to-score and self-harm path.

### Bishop mutation trial

The original Bishop tests caught exact off-by-one changes to both structured flags: reporting score 6 as above the NICE induction-method cutoff, and score 8 as not favourable. They missed an off-by-one in the explanation: changing `o.score >= 7` to `o.score > 7` made score 7 read as at or below the NICE cutoff even though the flag still said above. `distinguishes_score_six_seven_and_eight` now checks the explanation as well as the structured result. No scoring or interpretation code changed. The thresholds come from [NICE NG207](https://www.nice.org.uk/guidance/ng207/chapter/recommendations), recommendation 1.3.9 and the guideline's definition of the Bishop score; mutation testing checks the assertions, not the clinical validity of the thresholds.

Using `cargo-mutants` 27.1.0, run this from a disposable checkout to mutate only the Bishop module and run the leaf library tests:

```sh
cargo mutants --in-place --package clincalc --file src/calculators/bishop.rs \
  --no-default-features --cargo-arg=--locked --cargo-test-arg=--lib
```

The generator inverted the comparison in the explanation rather than generating the exact off-by-one, so the exact boundary changes were also tried separately, one at a time. For those checks run `cargo test --locked --no-default-features --lib calculators::bishop::tests` on each change and again after restoring the source.

### Calculator mutation sweep, 13 December 2026

The Bishop trial justified one wider sweep. `cargo-mutants` 27.1.0 ran offline against a clean, detached checkout at `a51e7016b8722c654457f9cd054cd291a92e2fff`. It targeted `src/calculators/**/*.rs` with the leaf library tests (`--no-default-features`, Cargo `--locked`, test `--lib`). The scope excludes the later NeoMate additions, other engine modules and integration or UI tests. A completed batch required a passing unmodified baseline and one recorded outcome for every planned mutant.

From 01:00 to 07:00 GMT, 14 of 16 batches completed: 8,638 of 9,864 planned mutations. Tests caught 5,771; 2,309 survived; 558 did not compile. There were no individual mutation timeouts in the completed batches. The window stopped batch 15 before it recorded results, and batch 16 had not started. Both were queued for the next window on the same revision. The original logs and diffs are local-only under `.private/reports/calculator-mutation-sweep/`; `overnight report 2026-12-13` identifies the scheduler logs.

To repeat one batch, prefetch dependencies and run from a disposable checkout. Batch numbers in the report start at 1; the tool's shard indices start at 0. Add `--list --json` to inventory a shard without running it.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=4 cargo mutants --no-config \
  --package clincalc --file 'src/calculators/**/*.rs' --no-default-features \
  --shard 0/16 --jobs 2 --jobserver-tasks 4 --copy-target false \
  --cargo-arg=--locked --cargo-test-arg=--lib
```

| Surviving change | Observable difference on a synthetic input | Regression test |
| --- | --- | --- |
| Heparin nomogram: replace subtraction with addition in the decrease-only branch | The returned rate went up while the structured action still said `decrease`. | [`decrease_only_reports_a_lower_infusion_rate`](../src/calculators/heparin_nomogram.rs) checks the action, signed adjustment and numeric result together. |
| APACHE II: add two instead of doubling creatinine points for acute renal failure | A three-point component became five points instead of six. The normal case never exercised the multiplier. | [`acute_renal_failure_doubles_creatinine_points`](../src/calculators/apache2.rs) checks the component and total with and without the modifier. |
| FENa: change the plasma creatinine rejection condition from `or` to `and` | Negative plasma creatinine produced a negative FENa labelled `pre_renal` rather than an input error. The original zero cases could still fail later in the computation. | [`rejects_each_negative_concentration`](../src/calculators/fena.rs) changes one analyte at a time and checks for refusal. |
| PESI: disable the class II match guard | The same total was labelled class III instead of II. An existing 85-point case asserted only the simplified score. | [`original_pesi_classes_change_at_published_boundaries`](../src/calculators/pesi.rs) checks the total and class on both sides of every cut-off. |
| Apgar: change the repeat-scoring message condition from `and` to `or` | A five-minute score of 10 still scored 10 but incorrectly displayed the low-score follow-up message. | [`repeat_scoring_statement_requires_below_seven_at_five_minutes`](../src/calculators/apgar.rs) checks that the message appears only when both conditions hold. |

These were test gaps, not defects reproduced in the unchanged engine. Each regression passed before and after an individual replay and failed on the named assertion with the saved mutation applied. To repeat a replay, use a disposable checkout with the regression tests. Run `cargo test --locked --no-default-features --lib calculators::<module>::tests::<test> -- --exact` on unchanged code, apply just the change described above, and rerun. Confirm that the named assertion fails, not just that the command returns non-zero. Remove the change and rerun the passing case. The clinical sources in the calculator modules remain the authority for the expected behaviour; this exercise does not validate the clinical rules or change any deployment status.

#### Lessons for other projects

- Assert the full observable contract. A right number can carry a wrong label; a right action can carry a wrong quantity. Test them together when users or downstream code see both.
- Exercise each side of a boundary, each input that can independently trigger refusal, and both the presence and absence of conditional output. In particular, an invalid input that is accidentally rejected downstream may leave the intended guard untested.
- Start with one named guarantee and one plausible mutation. Widen only to find more worthwhile tests. Prioritise demonstrated changes to output, refusal or user-facing meaning. The sweep produced 831 title, description, reference or schema survivors; check meaningful metadata through shared contracts where possible, rather than freezing prose or treating every survivor as a bug. Equivalent changes, compile failures and timeouts are not evidence of a coverage gap.
- For an overnight sweep, pin the revision, split the inventory into independent batches, retain the diffs, and check the baseline and outcome count before marking a batch complete. A scheduler exit of zero means the runner finished, not that every mutant was caught. Leave margin before the cutoff and rerun only incomplete batches. Keep the sweep out of routine PR CI; keep the resulting fast regression tests in it.

### Neonatal calculations

On 19 December 2026, eight of twelve hand-selected faults across CALC-128 to CALC-133 failed the leaf tests at `f53227c`. Four escaped. Each now fails the indicated test. Run `cargo test --locked --offline --no-default-features --lib` in a disposable checkout before each individual change, with the change and after restoration.

| Previously undetected change | Regression |
| --- | --- |
| Reject every mg input, including matching mg and mg/mL | `cancels_matching_units_without_rounding` expects 0.3125 mL for 1.25 mg and 4 mg/mL in the test-only candidate. |
| Raise the maximum phase duration from 30 to 31 seconds | `phase_limit_applies_to_each_time_independently` checks 30 seconds and 30.01 seconds for each phase. |
| Lower the PaO₂ minimum from 3 to 2 mmHg | `rejects_pressure_outside_the_input_range_before_conversion` checks both ends in mmHg and kPa. |
| Return `outcome.pao2_mmhg` in place of `outcome.index` | `returns_the_index_and_records_arterial_pressure_separately` checks the public result (OI 10) separately from the working (60 mmHg). |

The other eight changes multiplied daily volume by 24, multiplied GIR by weight instead of dividing, divided weight by the prescribed electrolyte rate, multiplied the additive amount by stock concentration, bypassed the unit mismatch check, substituted expiratory for inspiratory time in the numerator, omitted the factor of 100 in OI and divided kPa by the conversion factor. All twelve failed on replay and both unmodified runs passed. These checks exercise the existing input bounds. They do not establish clinical limits or validate the independent choice of method.
