# Clinical Risk Management Plan

Draft prepared 22 December 2026. CSO approval, date and signature pending. The July file set lacked a plan. This retrospective draft cannot establish that a plan was in force at project inception.

## Responsibilities and reviews

Marcus Baw, maintainer, coordinates engineering triage, evidence and corrections. The responsible organisation must confirm the manufacturer, appoint a qualified CSO, arrange clinical subject expertise and resource clinical risk management. The CSO must review scope, scheme, hazards, evidence and remaining risks, document decisions and approve the plan and case. No delegated clinical approval is assumed.

Proposed cadence: review the hazard log monthly and the case and source currency quarterly. Reassess on new guidance, incidents, changes to populations, predicates, formulae, interpretations, presentation, hosting or integrations and before material releases. Record reviewer, role, date, evidence, actions and next review. C017 is not yet operating.

## Risk scheme

The [register](HAZARD-LOG.md) retains its original local ordinal scales. Severity 1 to 5 means catastrophic, major, considerable, significant, minor. Likelihood 1 to 5 means very high, high, medium, low, very low. Lower numbers mean worse consequences or greater likelihood. Do not import these values as the `dcb0129-ig-example` axes. Risk labels are historical judgements. There is no approved matrix or evidence for calculating new labels from those numbers. `Pending` or null means unassessed and blocks acceptance. Record the original and residual rating separately. Preserve the original values and rationale if an approved mapping replaces this scheme.

Proposed acceptability criteria pending approval: no clinical release with unassessed, unacceptable or high residual risk. Reduce medium risk further unless the responsible organisation documents why further controls are impracticable and the clinical benefit justifies the risk. Low ratings still require evidence that controls operate. Every acceptance requires named, dated review, rationale, applicable configuration and CSO sign-off. No label, automated check or engineering change grants acceptance.

## Change and incident handling

1. Reproduce with synthetic inputs on the affected revision. Capture the calculation request, interpretation, working, references, visible result, unedited copy text and any differences by host. Identify affected releases and whether a saved result could outlive a correction.
2. Record the cause, harm, owner, controls, evidence and uncertainties in the [hazard log](HAZARD-LOG.md). Escalate possible serious harm promptly to the maintainer and responsible clinical lead. Consider withholding the affected feature, notifying users and correcting prior outputs. The responsible organisation must assess incident reporting obligations. Keep confidential reports private.
3. Check arithmetic and clinical claims separately. Follow the [interpretation review method](interpretation-review.md), including contrary cases, source population, guideline version, threshold precision and behaviour when data are unknown. Obtain independent clinical review for consequential advice. Recheck related calculators and downstream callers.
4. Add focused regression tests. Check each affected surface, including copied text and documentation, and record unresolved issues. Keep expensive mutation runs separate. Reassess intended purpose and regulatory implications before publishing revised claims. Track corrective actions to verification and communicate how to reassess stored results.
5. Before any clinical deployment, document intended use, clinical validation, usability, interface and host risks, approved risk criteria, residual and overall decisions, surveillance and rollback arrangements. Require a signed case for the actual revision and deployment-specific assessment where applicable. An evaluation build cannot satisfy this gate.
