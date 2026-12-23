# ClinCalc clinical safety

**Draft. No clinical sign-off.** ClinCalc is published for development, research, education and evaluation. Do not use it on its own to make decisions about an individual patient's care. Even a correct score can carry unsafe advice. See the [interpretation review](clinical-safety/interpretation-review.md) for examples from v0.6.1, proposed corrections and the implications for saved results.

| Field | Value |
|---|---|
| Spec Version | [2.0.0-draft.2](https://github.com/ohtf/SAFETY.md/blob/7f1f3ed3d486ddd5a1f5ae1a84e13b6b45111043/spec/specification.md) (working reference, gaps below) |
| Product | clincalc |
| Version | 0.6.1 (review baseline; changes on this branch are unreleased) |
| Standard | DCB0129 |
| Clinical Safety Officer | Appointment, name and registration pending |
| Organisation | Open Health Technology Foundation (project governance); responsible manufacturer to be confirmed |
| Role | maintainer |
| Relevant IT provider | not-assessed |
| Safety Case Status | draft |
| Hazard Log | [Structured register and controls](clinical-safety/HAZARD-LOG.md) |
| Applicable Standards | DCB0129, DCB0160 (deployment), UK MDR 2002 and EU MDR (applicability pending), health and care information standards (assessment pending) |
| Last Reviewed | No CSO review recorded |

## Scope and responsibility

Developers, researchers, educators and clinicians evaluating the software can explore calculator-specific scores, risk estimates and interpretations using synthetic cases. The Rust engine is stateless. The CLI, Python package, MCP and REST interfaces, desktop GUI and WASM playground add different risks. A form can infer negatives, a user can edit a summary, preferences may persist and hosts may transmit or retain results. The private REST testbed is restricted to synthetic inputs. It is separate from the public browser playground.

Marcus Baw remains the project maintainer and contact for engineering corrections. The November transfer to OHTF did not resolve the legal manufacturer role recorded in earlier drafts as Baw Medical Ltd. Clinical ownership, tier, risk criteria, acceptance and release approval remain outstanding. There is no recorded CSO decision supporting the July review date in the earlier draft. Reviews due 30 September (log), 3 October (case and overview) and 4 October 2026 (regulatory draft) remain overdue. The engineering review on 22-23 December did not reset those dates.

DCB0129 is the working standard. No compliance is claimed. The CSO details, clinical review date, approved risk scheme and ratings for H013 and H014 are missing. The draft records these gaps explicitly.

## Applicable standards and assurance domains

| Domain | Position and evidence | Responsible role |
|---|---|---|
| Clinical risk management | [Plan](clinical-safety/SAFETY-PLAN.md), [case](clinical-safety/SAFETY-CASE.md), [engine findings](clinical-safety/engine-findings-review.md). Tier 2 file structure pending CSO assessment. | Manufacturer and CSO to be confirmed |
| Deployment | No deployment approval. Assess the actual workflow, integrations, users, population and host controls under DCB0160 where applicable. | Deploying organisation |
| Device status | [Source publication position](regulatory/position-published-source-not-a-device.md) and [classification assessment](regulatory/mdr-classification.md) are drafts. Reconcile their intended purposes with this scope before release of changed clinical claims. | Maintainer to obtain specialist advice |
| Information standards | No determination of relevant IT provider status or applicable standards under the Data (Use and Access) Act 2025. | Responsible organisation to assess |

Report suspected clinical errors with the version, calculator, synthetic reproduction, expected result and source via [project issues](https://github.com/ohtf/clincalc/issues). Do not include patient data. Use [private security reporting](SECURITY.md) for vulnerabilities.
