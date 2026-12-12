<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# NeoMate calculation parity

This audit covers active calculation workflows in the consolidated NeoMate Flutter tree at `d2ae23bc63e185de699a357a5c73c9a466675897`. It uses the active call sites and typed Dart implementations, with the NeoMate source register and roadmap (`D16`–`D28`) as review context. Legacy files are not the feature list. [Calculator work is tracked by `CALC-*` ID](calculator-roadmap.md#neomate-calculation-parity).

## Calculations to share

| ClinCalc item | Active NeoMate calculation | What must be verified independently |
| --- | --- | --- |
| CALC-128 | `fluids/daily_fluid_volume.dart` | Dimensional conversion from a supplied prescription and the full 24-hour assumption. No choice of prescription. |
| CALC-129 | `fluids/glucose_infusion_rate.dart` | Reconcile NeoMate `SRC-001` with the current BAPM source; derive the concentration and time conversions independently. Do not inherit term-infant guidance as universal neonatal policy. |
| CALC-130 | `fluids/electrolyte_requirement.dart` | Check the amount and unit calculation independently. `SRC-002` (NICE NG154) is a parenteral nutrition guideline, not a universal source of prescribing ranges. |
| CALC-131 | `fluids/additive_volume.dart` | Confirm dimensional arithmetic with neonatal pharmacy and verify same-unit requirements. A computed volume is not evidence of preparation suitability or compatibility. |
| CALC-132 | `ventilation/mean_airway_pressure.dart` | Establish a suitable ventilation source and test the assumed pressure-time waveform, units and invalid settings. Do not describe a settings-derived estimate as measured mean airway pressure. |
| CALC-133 | `ventilation/oxygenation_index.dart` | Establish a suitable published definition, pressure units and worked vectors. Verify equivalent PaO₂ inputs and FiO₂ scale explicitly. Escalation is out of scope. |
| CALC-134 | `airway/endotracheal_tube_size.dart` | Verify the actual sizing method and boundary cases against authoritative sources. NeoMate `SRC-010` (BAPM airway safety) is a candidate for safety controls, not proof of the inherited weight bands. |
| CALC-135 | `airway/endotracheal_tube_lip_length.dart` | Establish the source, applicability and rights for the oral depth method. Verify the measurement origin; keep clinical placement checks in NeoMate. |
| CALC-136 | `lines/umbilical_venous_catheter.dart` | Establish separately sourced size and length rules; verify applicability and lengths with and without the stump as appropriate. NeoMate `SRC-011` (BAPM central venous access) does not by itself verify the inherited formula. |
| CALC-137 | `lines/umbilical_arterial_catheter.dart` | Establish arterial-specific size, length and target definitions. Verify numerical examples and measurement origin independently; keep placement confirmation in NeoMate. |

Paths in the table are relative to NeoMate's `lib/calculations/`. The active physiology form combines the volume, glucose and ventilation calculations; the compounding form combines electrolyte amount and additive volume. The airway and lines form combines the four placement aids. Form composition is not a separate calculation.

## Already covered or kept in NeoMate

- ClinCalc already has `apgar`; NeoMate's active admission checklist mentions Apgar but does not compute it. This is not a missing ClinCalc calculation. Holliday–Segar estimates maintenance fluid needs; it is not CALC-128. ClinCalc's `map` is arterial, not airway pressure.
- Named bolus and infusion preparation workflows stay in NeoMate (15 bolus records and nine infusion protocols at this snapshot). They combine shared forms of arithmetic with medicine, route, concentration, access and review rules. Do not add 24 drug-specific catalogue entries. A future proposal to extract common arithmetic would need explicit units, reviewed conformance evidence and a separate decision about where it is exposed. The active app does not provide a generic infusion calculator.
- Weight limits and measured versus estimated status, display rounding, fluid and electrolyte prescribing policy, checklists, escalation, and clinical warnings stay in NeoMate. The active weight field lets the user mark an entered weight as estimated; it does not calculate weight from gestation. A legacy estimated-weight table and possible growth features are not active parity gaps. Any future chart work must use reviewed, licensed reference data and coordinate with [ENG-010](roadmap.md#eng-010-generic-centile-engine).

## Verification before replacing Dart

Define the method, units, applicability, exclusions and rights from independently reviewed sources before porting. Write source-derived or independently derived worked examples first, then compare to the pinned Dart behaviour on synthetic fixtures. Record intentional differences rather than reproducing defects or unverified clinical policy. Cover boundaries, unsupported units, invalid and non-finite inputs, numeric extremes and host display rounding. For any bundled use, NeoMate must verify the exact engine revision, unchanged approved workflow, offline behaviour and integrated hazard controls before removal of the Dart implementation. Engineering verification and Dart parity do not constitute clinical sign-off. No third-party tables, dosing content or inherited implementation code were copied for this audit.

## CALC-128 first implementation

The input is a positive finite weight in kg and a positive finite, already-prescribed volume in mL/kg/day. Multiplying cancels kg and gives mL/day. Dividing by 24 gives mL/h for continuous, uniform delivery over the full day, using the day/hour relation in [NIST SP 811, table 6](https://www.nist.gov/pml/special-publication-811/nist-guide-si-chapter-5-units-outside-si#table6). [NICE NG154](https://www.nice.org.uk/guidance/ng154/chapter/Recommendations) provides neonatal nutrition context, not a range, recommendation or validation source for this converter.

ClinCalc registers the converter as `daily_fluid_volume` for evaluation only. Its tests use independent dimensional examples and a separate regression vector from NeoMate's `test/calculations/fluids/daily_fluid_volume_test.dart`. It returns both unrounded quantities, rejects non-positive or non-finite inputs and rejects results that overflow or underflow to zero. The latter is a deliberate guard against representing positive input as no fluid. It has no inherited neonatal weight cutoffs or prescription limits. The browser playground uses the existing JSON panel; there is no separate scoring implementation. Registration does not constitute clinical approval, and the NeoMate Dart implementation is unchanged.

The acceptance tests address arithmetic and accepted units ([hazard log](../clinical-safety/HAZARD-LOG.md), H001 and H002). An explicit kg input cannot detect a gram value entered as kg. NeoMate still needs to verify its weight conversion and approved limits in the integrated workflow (H002 and H003). Neither hazard is closed by this candidate.

## Evaluation calculations and release holds

The [clinical queries](queries.md) record conflicts, options and the evidence needed for a decision. They do not change either project's calculation behaviour.

| Item | Evidence and disposition |
| --- | --- |
| CALC-129 | Registered as `glucose_infusion_rate` for evaluation. The [BAPM framework, Appendix 4, September 2024 correction](https://www.bapm.org/resources/identification-and-management-of-neonatal-hypoglycaemia-in-the-full-term-infant-birth-72-hours) gives mL/kg/day divided by 144 times concentration in % w/v, with output in mg/kg/min. Independently convert g/100 mL to mg/mL, hours to minutes and divide by kg. The two forms agree. This is single-infusion arithmetic, with no treatment targets, and does not extend the framework's term-infant guidance to preterm infants or later ages. |
| CALC-130 | Registered as `daily_electrolyte_amount` for evaluation. [NICE NG154, section 1.5](https://www.nice.org.uk/guidance/ng154/chapter/Recommendations#constituents-of-neonatal-parenteral-nutrition) confirms the mmol/kg/day convention. Multiplication by weight cancels kg; the electrolyte name labels the result and never selects a recommendation. No mEq or stock conversion. |
| CALC-131 | Test-only code. Tests cover exact and exceeded volume ceilings, mismatched units and nonrepresentable results. Pharmacy review of stock identity, units, limits and the quantity being converted is tracked in [Q1](queries.md#q1---electrolyte-additive-volume-what-exactly-may-be-converted). |
| CALC-132 | Registered as `mean_airway_pressure` for evaluation. [Boros 1979](https://pubmed.ncbi.nlm.nih.gov/758387/) tested squared versus triangular pressure waveforms in neonates. The independent estimate integrates two constant-pressure phases and divides by total cycle time. It requires explicit confirmation of the rectangular assumption and is not a measured pressure or a recommendation for settings. |
| CALC-133 | Registered as `oxygenation_index` for evaluation. [Rawat et al.](https://doi.org/10.1159/000369774) define the conventional neonatal OI equation with FiO₂ as a fraction multiplied by 100. PaO₂ must be explicitly tagged mmHg or kPa. Tests compare independent equivalent measurements using the NIST conversion already used in ClinCalc. The NeoMate question of whether to chain the CALC-132 settings estimate instead of using the ventilator-reported value is tracked in [Q2](queries.md#q2---oxygenation-index-may-an-estimated-airway-pressure-be-used). No disease or escalation thresholds. |
| CALC-134 | Withheld pending agreement on method, population, exact size endpoints and rights ([Q3](queries.md#q3---endotracheal-tube-size-which-rule-governs-exact-boundaries)). |
| CALC-135 | Withheld pending agreement on oral insertion-depth method, population, measurement origin and rights ([Q4](queries.md#q4---oral-endotracheal-tube-depth-which-method-and-measurement-origin)). |
| CALC-136 | Withheld. The inherited preterm size conflict is tracked in [Q5](queries.md#q5---umbilical-venous-catheter-size-how-should-preterm-infants-be-handled); the competing depth formulae and stump convention in [Q6](queries.md#q6---umbilical-venous-catheter-depth-which-named-formula-and-stump-convention). |
| CALC-137 | Withheld pending a reviewed arterial size rule, target, population and stump convention ([Q7](queries.md#q7---umbilical-arterial-catheter-which-size-rule-and-target-are-supported)). |

The GIR and square-wave mean airway pressure inputs retain NeoMate's broad numerical guards as supported input limits, not as safe prescription or ventilator limits. OI requires positive reported airway pressure and makes no clinical claim about its numerical input limits. These checks address H001 to H003 and the naming risk in H005 in the [hazard log](../clinical-safety/HAZARD-LOG.md). They cannot detect a number entered under the wrong unit, validate a clinical decision, or approve integration. No NeoMate workflow, clinical policy or Dart implementation is changed.
