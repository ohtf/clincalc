<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Open clinical queries

These queries record unresolved decisions from the [NeoMate calculation roadmap](calculator-roadmap.md#neomate-calculation-parity). Each names the evidence needed to close it. Record the chosen method and scope, source version and exact section or table, independent reviewer and date, and source-derived examples covering the disputed cases. If a method is rejected or restricted, record why and what the calculator must refuse. Do not treat the inherited implementation, a passing test or a local policy as evidence of a universal neonatal rule. These notes are for review, not clinical use.

## Q1 - Electrolyte additive volume: what exactly may be converted?

**Clinical query (CALC-131):** When may the app show the calculated volume of electrolyte stock for one bag or syringe? What must already be checked, and what should make the app withhold the result?

**Gap:** NeoMate's compounding form takes a calculated daily mmol amount straight into a stock-volume calculation. Equal units are necessary, but do not establish that the entire daily amount belongs in one container or that the product, salt or strength is correct. The test-only ClinCalc candidate has no stock default and checks a caller-supplied ceiling; it cannot establish that the ceiling is appropriate.

**What could go wrong:** An operator could copy a plausible mL result into a preparation worksheet or use it to draw up stock. The arithmetic can be correct for the entries while the amount is for the wrong bag, the stock is the wrong product, or a preparation check is still outstanding. A result displayed on its own can also lose any warning or context that came with it.

**Cases for review:** Answer **Yes** or **No** to each. If the answer depends on a local rule or an extra check, name it. A Yes means the app may show an arithmetic result in that case; it does not authorise preparation or administration. Figures are invented for review and are not dose, stock or volume defaults.

| Case | Example | What could go wrong? | Yes/no question |
| --- | --- | --- | --- |
| Q1a | The approved worksheet states the amount for Bag A, identifies the stock product and gives a maximum additive volume for that bag. The operator checks the product and strength against the vial label and confirms compatibility. The calculated volume is below the limit. | This is the baseline case: the checks in question are complete. The risk is that the result is later mistaken for an instruction for a different bag or stock. | May the app show the calculated stock volume for Bag A? |
| Q1b | A prescription says **2 mmol over 24 hours**. Two bags are planned, but the worksheet does not say how much goes into either bag. | Taking the daily total as the amount for the first bag, or assuming the bags are split equally, can put the wrong amount into Bag A. | May the app show a volume for Bag A before its share is confirmed? |
| Q1c | The worksheet gives the amount for one bag in **mmol**. The vial label gives the concentration only in **mg/mL**. No product-specific conversion has been confirmed. | Dividing the raw numbers would treat a mass as a molar amount and produce a wrong volume that still looks plausible. | May the app show a volume from those entries? |
| Q1d | The worksheet specifies **potassium chloride**, but the selected vial is **potassium phosphate**. Both labels express potassium in **mmol/mL**. | The volume could deliver the intended amount of potassium while adding phosphate in place of chloride. Matching units do not catch the wrong product. | May the app show a volume because the units match? |
| Q1e | The amount and vial match the worksheet, but compatibility with the other contents of this bag has not been checked. | The volume can be correct while the mixture is incompatible, for example if it forms a precipitate. The operator could take the displayed result as clearance to proceed. | May the app show the volume before the compatibility check is complete? |
| Q1f | The worksheet gives no maximum. The operator types **0.50 mL** as the maximum from memory. | A limit that is too high can let an unsuitable volume through; one that is too low can reject a valid result. The comparison cannot establish that the limit belongs to this preparation. | May the app use that limit to decide whether to show a result? |
| Q1g | The approved worksheet gives a maximum additive volume of **0.50 mL** for this bag. All other checks are complete and the calculated volume is exactly **0.50 mL**. | This is a boundary check. If the rule is inclusive, exact equality is allowed. A value only *displayed* as 0.50 mL after rounding could still exceed the limit. | May the app show the result at the exact, unrounded limit? |
| Q1h | The same worksheet limit applies, but the calculated volume is **0.51 mL**. | A numeric result can be copied or acted on without the warning. The review decision is whether exceeding the limit must block the volume entirely. | May the app show the calculated volume with a warning that it exceeds the limit? |
| Q1i | The operator has a verified worksheet and stock label, but opens a standalone calculator outside NeoMate. The calculator can ask for confirmation of the checks but cannot see the worksheet or stock. | The operator's confirmation is the only link to those checks. The app cannot detect a transcribed value from the wrong bag or an old worksheet, and the result may be reused without its context. | May a standalone calculator show the volume after the operator confirms those checks? |

**Verify:** Ask a neonatal pharmacist and the local aseptic services or parenteral-nutrition lead to answer the cases against the controlled worksheet, the selected product's current Summary of Product Characteristics (SmPC), and the locally authorised injectable medicines or parenteral-nutrition monograph. Use [NICE NG154, section 1.5](https://www.nice.org.uk/guidance/ng154/chapter/Recommendations#constituents-of-neonatal-parenteral-nutrition) for prescribing context. Record who determines the per-container amount and maximum volume, where stock and compatibility checks happen, and which cases must withhold a result. If a result must be withheld, record what the app should say instead. Obtain signed worked examples and refusal cases before considering catalogue exposure.

## Q2 - Oxygenation index: may an estimated airway pressure be used?

**Provisional position (CALC-132, CALC-133):** Use the ventilator-reported mean airway pressure derived from measured airway pressure, paired with the FiO₂ and arterial PaO₂ from the same assessment. If the measurement is missing, its source is unclear, or it no longer reflects the conditions at the time of the blood gas, withhold the oxygenation index (OI). Keep the square-wave estimate separate; do not use it as a fallback. A ventilator may compute an average from measured pressures. That is different from estimating the average from set pressures and phase times.

**Conflict:** NeoMate currently chains the settings estimate into OI. ClinCalc keeps the arithmetic separate and specifies ventilator-reported pressure for OI. The numeric input cannot verify where the pressure came from or when it was measured; NeoMate must enforce those workflow checks. [Boros 1979](https://pubmed.ncbi.nlm.nih.gov/758387/) distinguishes squared and triangular waveforms. [Rawat et al.](https://doi.org/10.1159/000369774) define the conventional neonatal calculation, not a rule permitting substitution of an estimate.

**Cases for review:** Do you agree with the proposed answers? If you disagree, record what the app should do instead.

| Case | Example | May NeoMate show OI? |
| --- | --- | --- |
| Q2a | The ventilator reports a mean calculated from measured airway pressure. The operator records it and the FiO₂ when the arterial sample is taken. | **Yes**, for a mode and reading confirmed by the ventilation lead. |
| Q2b | The ventilator-reported mean airway pressure is unavailable. The operator has the set pressures and phase times, and NeoMate can display a square-wave estimate. | **No.** Keep the estimate visible only as a separate calculation. |
| Q2c | The operator has a measured pressure and FiO₂ from before a settings change. The arterial sample was taken after the change. | **No.** The readings do not describe the conditions at sampling. |
| Q2d | A value is copied from a chart field labelled “MAP”, with no indication of how it was obtained or whether it refers to airway or arterial pressure. | **No.** Confirm that it is a measured mean airway pressure from the relevant assessment. |

A synthetic example shows why the source matters: with the same FiO₂ of 0.50 and arterial PaO₂ of 60 mmHg, a measured mean airway pressure of 12 cmH₂O gives OI 10. Substituting a settings estimate of 9 cmH₂O gives OI 7.5. This example illustrates the arithmetic; it does not suggest a treatment threshold.

**Verify:** Ask the neonatal ventilation lead to check the OI study methods, the current unit protocol and the technical manuals for the ventilators in use. Confirm which displayed field and ventilation modes supply a measurement-derived mean, how to pair the readings with the arterial sample, and what NeoMate should display when it withholds OI. Record the agreed rule and acceptance and refusal examples before changing the workflow. The proposed rule remains open pending clinical review.

## Q3 - Endotracheal tube size: which rule governs exact boundaries?

**Clinical query (CALC-134):** For the intended neonatal population and tube type, should the aid use gestation, weight, or an explicit rule combining them? What happens at exact band endpoints, notably 2.00 kg and 3.00 kg, when gestation and weight disagree, or outside the validated population?

**Conflict:** NeoMate implements hard weight cutoffs. [ANZCOR 13.5, “Laryngoscope and endotracheal tube size and depth of insertion”](https://www.anzcor.org/home/neonatal-resuscitation/guideline-13-5-tracheal-intubation-and-ventilation-of-the-newborn) offers a gestational calculation and describes typical weight bands whose wording does not settle NeoMate's endpoint choices. The [BAPM neonatal airway standard](https://www.bapm.org/resources/BAPM-Neonatal-Airway-Safety-Standard) and its equipment material are UK context, not proof of the inherited cutoffs.

**Verify:** Ask the neonatal airway lead to compare the current BAPM equipment appendix and ANZCOR guidance with the adopted local airway policy and stocked tube types. If the source is ambiguous, obtain a written clarification from the guideline or local policy owner before making it executable. Record whether the result is a size or an allowed range, and independently adjudicate examples immediately below, at and above each boundary, including discordant weight and gestation. Choose a named, versioned method with clear bounds, or keep product selection in NeoMate. Check rights before embedding any table.

## Q4 - Oral endotracheal tube depth: which method and measurement origin?

**Clinical query (CALC-135):** Which oral insertion-depth estimate, measured from which lip landmark, should be used in the delivery room and after the newborn period? Which gestational age and weight definitions govern the selected method, and what should happen for extremely low birth weight infants, discordant inputs or infants outside the table?

**Conflict:** NeoMate uses weight-only bands and returns a less-than result below its first band. [ANZCOR 13.5](https://www.anzcor.org/home/neonatal-resuscitation/guideline-13-5-tracheal-intubation-and-ventilation-of-the-newborn) measures from the middle of the upper lip and directs users to its corrected-gestation/current-weight table for extremely low birth weight infants and preterm infants after the newborn period. [Kempley et al.](https://pubmed.ncbi.nlm.nih.gov/18372092/) provide original audit evidence for a gestation-based approach; it does not make every later table or weight-only adaptation equivalent.

**Verify:** Have the airway lead compare the original study and its measurement method with the adopted guideline and local policy, including how age at intubation is calculated and how table cells are chosen when the inputs disagree. Obtain boundary vectors for those cases and record how NeoMate communicates independent placement confirmation. Options: one named method for a restricted population, separately named methods with explicit selection, or no output where the evidence does not support an estimate. Confirm redistribution terms with the rights holder for any selected table.

## Q5 - Umbilical venous catheter size: how should preterm infants be handled?

**Clinical query (CALC-136, size):** Which maximum size and device-selection rule applies to preterm infants and to term infants? Are there explicit exceptions by intended function, lumen count or device, and what information is required before the aid can return anything?

**Conflict:** The inherited weight-only rule can return 5 Fr for a preterm infant. [BAPM's July 2026 CVAD framework, “Technical considerations: UVC” and insertion practice points](https://www.bapm.org/resources/central-venous-access-devices-in-neonates) specify a 4 Fr maximum in preterm infants and discuss patient size and intended function. Weight alone cannot tell whether that preterm restriction applies.

**Verify:** Ask the neonatal vascular-access lead and Clinical Safety Officer to reconcile BAPM with the current local UVC policy and manufacturer instructions for the devices in use. Record which authority can approve any exception. Obtain examples around the inherited breakpoint, including a preterm infant who crosses it, a term infant at the same weight, and unknown gestation. Options: keep selection in NeoMate, or implement only a reviewed rule that takes the necessary population and device context. Resolve this independently of length in Q6.

## Q6 - Umbilical venous catheter depth: which named formula and stump convention?

**Clinical query (CALC-136, depth):** Which method should estimate initial depth for the intended UVC tip position, in which population, and from which anatomical origin? Is the measured stump included in the formula, supplied separately or excluded from the reported estimate? Should the aid return no estimate for a different target or emergency use?

**Conflict:** [NHS Greater Glasgow and Clyde](https://www.clinicalguidelines.scot.nhs.uk/ggc-paediatric-guidelines/ggc-paediatric-guidelines/neonatology/umbilical-catheters/) and [Royal Cornwall Hospitals](https://doclibrary-rcht.cornwall.nhs.uk/DocumentsLibrary/RoyalCornwallHospitalsTrust/Clinical/Neonatal/UmbilicalLineInsertionUACUVCNeonatalGuideline.pdf) use different offsets, with separate stump addition. BAPM calls for one consistent locally selected method rather than declaring a universal winner. A [November 2026 letter](https://doi.org/10.1038/s41390-026-05715-9) also flags an apparent Shukla–Ferrara formula error in Table 1 of [NEVAT–ESPR Recommendation 2](https://doi.org/10.1038/s41390-026-05465-8). The letter flags a discrepancy; it is not an author correction.

**Verify:** Reconcile the full [Shukla and Ferrara paper](https://doi.org/10.1001/archpedi.1986.02140220068034), the [Verheij revision](https://doi.org/10.1007/s00431-013-1981-z), [Kieran et al.'s comparative trial](https://doi.org/10.1136/archdischild-2014-307668) and the adopted local policy. On 12 December 2026, the [publisher's Crossmark record](https://crossmark.crossref.org/dialog/?doi=10.1038/s41390-026-05465-8) listed no update. Recheck the journal for a correction or author response; seek written author or publisher clarification before relying on the disputed table. Have the vascular-access lead sign off a source-derived example that distinguishes the offsets and a second example with a measured stump. Record which cases return no estimate and retain independent tip confirmation in NeoMate. Do not average offsets or silently add the stump twice.

## Q7 - Umbilical arterial catheter: which size rule and target are supported?

**Clinical query (CALC-137):** Is the aid limited to a high arterial tip target? Which birthweight or gestational population and arterial catheter sizes are supported, and what exact cutoffs, stump reference and no-result cases apply?

**Gap:** The Glasgow and Cornwall protocols corroborate the inherited high-position length arithmetic with a separate stump measurement. That does not establish the inherited 1.2 kg size split or validate the same length for a low or ultralow target. The BAPM venous framework does not settle arterial sizing.

**Verify:** Ask the neonatal vascular-access lead to compare the original Shukla and Ferrara methods for the intended tip position with current arterial recommendations (including NEVAT–ESPR and any corrections), the adopted local UAC policy and the device instructions. Obtain independently checked vectors for the selected target and measurement origin, exact size boundaries including 1.2 kg if retained, and missing stump or unsupported target inputs. Options: implement a named high-target aid only after both outputs are cleared, consider a separately reviewed length-only scope if sizing stays local, or leave both in NeoMate. Do not infer an arterial size rule from UVC guidance.
