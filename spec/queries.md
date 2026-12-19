<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Neonatal calculation questions

The [NeoMate roadmap](calculator-roadmap.md#neomate-calculation-parity) separates calculation methods from clinical workflow. These notes cover the method, inputs, units, supported population and expected outputs. For each method, record the primary source and exact section or table, redistribution terms, independent reviewer and date, worked examples and cases outside its scope. A vote or agreement with Dart cannot establish a formula's correctness.

NeoMate holds the screen cases in `spec/workflow-review-cases.md` and the device questions in `spec/clinical-review-questions.md` (CRQ-10 to CRQ-16). The case identifiers below preserve the links between the reviews. These are review notes only.

## Q1 - Electrolyte additive volume: what exactly may be converted?

**CALC-131:** Divide the amount already assigned to one preparation by the stock concentration for the same substance. Return mL without preparation-specific rounding. Never infer a bag's share of a daily total. Ask neonatal pharmacy to verify the amount basis and whether to support both mmol with mmol/mL and mg with mg/mL. Obtain independently checked examples for each supported pair.

- **Q1c:** Should 1.25 mmol divided by 2.5 mmol/mL give 0.5 mL, while 1.25 mmol with 2.5 mg/mL returns an error? These are synthetic values. Reject mismatched units, non-positive or non-finite inputs and unrepresentable results.
- **Q1i:** Should this ever be available as a standalone calculator? A standalone caller cannot verify the worksheet or vial. Keep it test-only pending pharmacy review and a separate catalogue decision.

NeoMate owns Q1a, Q1b and Q1d to Q1h (CRQ-50 and CRQ-53), including the preparation limit. Those screen decisions do not block testing the division.

## Q2 - Oxygenation index: may an estimated airway pressure be used?

**CALC-132 and CALC-133:** No further arithmetic decision. The square-wave estimate requires explicit waveform confirmation ([Boros 1979](https://pubmed.ncbi.nlm.nih.gov/758387/)). Conventional OI takes contemporaneous ventilator-reported mean airway pressure, FiO₂ as a fraction and unit-tagged arterial PaO₂ ([Rawat et al.](https://doi.org/10.1159/000369774)). For example, 12 cmH₂O × 0.50 × 100 / 60 mmHg gives OI 10. Keep the two calculations independent.

NeoMate owns the open measurement and timing review (Q2a to Q2d, CRQ-54 and CRQ-55). Its provisional position requires a mean derived from measured pressures. ClinCalc cannot establish provenance from a number.

## Q3 - Endotracheal tube size: which rule governs exact boundaries?

**CALC-134:** Keep product selection in NeoMate (CRQ-10) unless a named, reusable method is selected. [ANZCOR 13.5, “Laryngoscope and endotracheal tube size and depth of insertion”](https://www.anzcor.org/home/neonatal-resuscitation/guideline-13-5-tracheal-intubation-and-ventilation-of-the-newborn) offers a gestational calculation and typical weight bands. Neither those bands nor the [BAPM airway standard](https://www.bapm.org/resources/BAPM-Neonatal-Airway-Safety-Standard) establishes NeoMate's exact cutoffs.

If pursued, ask the airway lead to identify the governing method, tube type and population. Verify whether it returns a size or range, with examples just below, at and above each boundary (including 2.00 and 3.00 kg), discordant gestation and weight, and unsupported inputs. Seek written clarification for ambiguous endpoints.

## Q4 - Oral endotracheal tube depth: which method and measurement origin?

**CALC-135:** Which named oral depth method, lip landmark and population should ClinCalc support? [ANZCOR 13.5](https://www.anzcor.org/home/neonatal-resuscitation/guideline-13-5-tracheal-intubation-and-ventilation-of-the-newborn) measures from the middle of the upper lip and directs users to its corrected-gestation/current-weight table for extremely low birth weight infants and preterm infants after the newborn period. The [Kempley audit](https://pubmed.ncbi.nlm.nih.gov/18372092/) studied a gestation-based approach. Neither establishes the inherited weight-only bands.

Ask the airway lead to verify the definitions of age at intubation and weight, how to handle discordant inputs and what falls outside the method. Check table rights and obtain boundary examples, including below the first band. NeoMate covers placement confirmation (CRQ-11 to CRQ-13 and CRQ-16).

## Q5 - Umbilical venous catheter size: how should preterm infants be handled?

**CALC-136, size:** Defer device selection to NeoMate (CRQ-14). The inherited weight-only rule can return 5 Fr for a preterm infant. [BAPM's July 2026 CVAD framework, “Technical considerations: UVC” and insertion practice points](https://www.bapm.org/resources/central-venous-access-devices-in-neonates) specifies a 4 Fr maximum in preterm infants and discusses patient size and intended function. Weight cannot establish gestation. Do not encode the inherited split. A future sizing method would need independent review for preterm, term and unknown gestation at the same weight. This does not block Q6.

## Q6 - Umbilical venous catheter depth: which named formula and stump convention?

**CALC-136, depth:** Which named method, population, target tip position and anatomical origin should the estimate cover? Is stump length included, added separately or excluded? [NHS Greater Glasgow and Clyde](https://www.clinicalguidelines.scot.nhs.uk/ggc-paediatric-guidelines/ggc-paediatric-guidelines/neonatology/umbilical-catheters/) and [Royal Cornwall Hospitals](https://doclibrary-rcht.cornwall.nhs.uk/DocumentsLibrary/RoyalCornwallHospitalsTrust/Clinical/Neonatal/UmbilicalLineInsertionUACUVCNeonatalGuideline.pdf) use different offsets with separate stump addition. BAPM calls for a consistent locally selected method. A [November 2026 letter](https://doi.org/10.1038/s41390-026-05715-9) flags a possible error in Table 1 of [NEVAT–ESPR Recommendation 2](https://doi.org/10.1038/s41390-026-05465-8). The letter does not correct the table.

Reconcile [Shukla and Ferrara](https://doi.org/10.1001/archpedi.1986.02140220068034), the [Verheij revision](https://doi.org/10.1007/s00431-013-1981-z), [Kieran et al.'s trial](https://doi.org/10.1136/archdischild-2014-307668) and the adopted policy. On 12 December 2026 the [publisher's Crossmark record](https://crossmark.crossref.org/dialog/?doi=10.1038/s41390-026-05465-8) listed no update. Recheck for a correction or obtain written clarification before relying on the table. Ask the vascular-access lead for examples distinguishing the offsets, a measured stump counted once, and unsupported targets or emergency use.

## Q7 - Umbilical arterial catheter: which size rule and target are supported?

**CALC-137:** Should ClinCalc consider only a high-target length estimate, leaving size selection to NeoMate (CRQ-15)? The Glasgow and Cornwall protocols cited in Q6 corroborate the inherited high-position length arithmetic with separate stump measurement. They do not validate low or ultralow targets or the inherited 1.2 kg size split. Venous guidance cannot establish an arterial rule.

Ask the vascular-access lead to check the original Shukla and Ferrara methods against current arterial recommendations, any corrections and the adopted policy. Obtain independently checked examples for the supported population, weight basis, measurement origin, missing stump and unsupported targets. Assess any future size rule separately against device instructions, including exact boundaries.
