# Example inputs

Ready-to-run JSON inputs for the `clincalc` CLI, one per file. They exist so you never have to invent your own test data: clone the repo and pipe a file straight in.

```bash
clincalc calc feverpain --input examples/feverpain.json   # from the file
cat examples/auditc.json | clincalc calc auditc --input -  # or over a pipe
```

| File | Calculator | What it shows |
|---|---|---|
| `feverpain.json` | `feverpain` | Five yes/no criteria. At 3 points, NICE NG84 allows no antibiotic or a back-up prescription for uncomplicated sore throat. |
| `centor.json` | `centor` | Tonsillar swelling without exudate: Centor 2, McIsaac 3. Requires the updated input schema after v0.6.1. |
| `duke-iscvid.json` | `duke_iscvid` | One major criterion and a documented temperature of 38.6°C give possible infective endocarditis. Include `maximum_documented_temperature_c` even when no valid measurement was documented (`null`). |
| `gad7.json` | `gad7` | A questionnaire: seven 0-3 responses summing to 11 (moderate anxiety). |
| `auditc.json` | `auditc` | An array plus an enum (`sex`) - an alcohol screen scoring 7 (positive). |
| `news2.json` | `news2` | Mixed vitals with enums - an acutely unwell patient scoring 7 (high). |

The [Walkthrough](https://ohtf.github.io/clincalc/walkthrough/) covers FeverPAIN, GAD-7, AUDIT-C and NEWS2. Check the installed input contract with `clincalc calc <name> --schema` or print a fillable template with `clincalc calc <name>`.
