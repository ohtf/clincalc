// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::{fs, path::Path};

use clincalc::CalcError;
use serde_json::Value;

/// H004/C010: a `required` key can still be an Option in Rust. Remove
/// each key from a working request so another error cannot mask a default.
#[test]
fn examples_reject_omitted_required_fields() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    for entry in fs::read_dir(examples).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let name = path
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .replace('-', "_");
        let calc = clincalc::get(&name).unwrap_or_else(|| panic!("unknown calculator: {name}"));
        let input: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        calc.calculate(&input)
            .unwrap_or_else(|err| panic!("{name}: invalid example: {err}"));
        let schema = calc.input_schema();
        if let Some(required) = schema["required"].as_array() {
            for field in required {
                let key = field.as_str().unwrap();
                let mut incomplete = input.clone();
                assert!(incomplete.as_object_mut().unwrap().remove(key).is_some());
                assert!(
                    matches!(calc.calculate(&incomplete), Err(CalcError::InvalidInput(_))),
                    "{name}: accepted missing {key}"
                );
            }
        }
    }
}
