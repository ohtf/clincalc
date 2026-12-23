// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The calculator implementations.
//!
//! Each module exposes a strongly-typed `Input` struct, a pure `compute`
//! function, a `build_response` adapter to [`crate::CalculationResponse`], and a
//! unit struct implementing [`crate::Calculator`]. Register new calculators in
//! [`crate::all`].

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::CalcError;

/// Serde can read structs from positional arrays and unit variants from
/// objects like `{"normal":null}`. Neither is a valid clinical observation.
pub(crate) fn parse_object<T: DeserializeOwned>(input: &Value) -> Result<T, CalcError> {
    parse_with_fields(input, &[], &[])
}

/// Current schemas allow scalars, lists of scalars and named objects of
/// scalars. An optional key need not accept null. Check the two exceptions
/// to the default shape here, before Serde can turn null into omission.
/// Registry tests compare both field lists with the published schemas.
fn parse_with_fields<T: DeserializeOwned>(
    input: &Value,
    object_fields: &[&str],
    nullable_fields: &[&str],
) -> Result<T, CalcError> {
    let fields = input.as_object().ok_or_else(|| {
        CalcError::InvalidInput("expected a JSON object with named inputs".into())
    })?;
    for (field, value) in fields {
        let expects_object = object_fields.contains(&field.as_str());
        let unexpected_object = match value {
            Value::Null if nullable_fields.contains(&field.as_str()) => continue,
            Value::Null => {
                return Err(CalcError::InvalidInput(format!("{field} cannot be null")));
            }
            Value::Object(entries) => !expects_object || entries.values().any(Value::is_object),
            _ if expects_object => {
                return Err(CalcError::InvalidInput(format!(
                    "{field} must be an object with named fields"
                )));
            }
            Value::Array(items) => items.iter().any(Value::is_object),
            _ => false,
        };
        if unexpected_object {
            return Err(CalcError::InvalidInput(format!(
                "unexpected object in {field}"
            )));
        }
    }
    T::deserialize(input).map_err(|error| CalcError::InvalidInput(error.to_string()))
}

/// Match the declared 18-120 input range where used. The upper bound is a
/// software limit, not evidence of clinical validation at every age.
fn check_adult_age(age: u8) -> Result<(), CalcError> {
    if !(18..=120).contains(&age) {
        return Err(CalcError::InvalidInput(
            "Age must be between 18 and 120 years for this calculator".into(),
        ));
    }
    Ok(())
}

/// Keep a displayed number on the same side of a cut-off as the value
/// used for classification. Prefer a few more decimals to full precision.
fn within_band<T: PartialEq>(value: f64, rounded: f64, classify: impl Fn(f64) -> T) -> f64 {
    let band = classify(value);
    if rounded.is_finite() && classify(rounded) == band {
        return rounded;
    }
    for scale in [100.0, 1000.0, 10_000.0] {
        let candidate = (value * scale).round() / scale;
        if candidate.is_finite() && classify(candidate) == band {
            return candidate;
        }
    }
    value
}

#[test]
fn rounding_does_not_replace_a_finite_value_with_infinity() {
    assert_eq!(within_band(f64::MAX, f64::INFINITY, |v| v > 0.0), f64::MAX);
}

#[cfg(test)]
mod response_tests;

pub mod aa_gradient;
pub mod abcd2;
pub mod abpi;
pub mod acmi;
pub mod ag_ratio;
pub mod alcohol_units;
pub mod alvarado;
pub mod amts;
pub mod anc;
pub mod anion_gap;
pub mod apache2;
pub mod apgar;
pub mod ardsnet_predicted_body_weight;
pub mod asa_physical_status;
pub mod ascvd;
pub mod asrs;
pub mod audit;
pub mod auditc;
pub mod barthel;
pub mod basdai;
pub mod binet;
pub mod bisap;
pub mod bishop;
mod blood_gas;
pub mod bmi;
pub mod bode;
pub mod body_adiposity_index;
pub mod body_fat_circumference;
pub mod body_surface_area;
pub mod braden;
pub mod bun_creatinine_ratio;
pub mod cage;
pub mod cam_icu;
pub mod canadian_cspine;
pub mod canadian_ct_head;
pub mod canadian_syncope_risk;
pub mod caprini;
pub mod carboplatin_calvert;
pub mod centor;
pub mod cha2ds2_va;
pub mod cha2ds2vasc;
pub mod chalice;
pub mod charlson;
pub mod child_pugh;
pub mod ciwa_ar;
pub mod ckd_risk;
pub mod cockcroft_gault;
pub mod corrected_calcium;
pub mod corrected_sodium;
pub mod cows;
pub mod curb65;
pub mod daily_electrolyte_amount;
pub mod daily_fluid_volume;
pub mod das28;
pub mod dots;
pub mod duke_iscvid;
pub mod durnin_womersley_skinfold;
pub mod egfr;
pub mod ehra;
#[cfg(test)]
mod electrolyte_additive_volume;
pub mod energy_requirement;
pub mod energy_restricted_protein_target;
pub mod epds;
pub mod euroscore2;
pub mod familial_hypercholesterolaemia;
pub mod fat_free_mass_index;
pub mod fena;
pub mod feurea;
pub mod feverpain;
pub mod fib4;
pub mod findrisc;
pub mod four_ts;
pub mod fourat;
mod fractional_excretion;
pub mod free_water_deficit;
pub mod gad7;
pub mod gcs;
pub mod gestational_age;
pub mod glasgow_blatchford;
pub mod glasgow_imrie;
pub mod gleason;
pub mod glucose_infusion_rate;
pub mod grace;
pub mod hasbled;
pub mod hba1c_eag;
pub mod heart;
pub mod heparin_nomogram;
pub mod hinchey;
pub mod holliday_segar;
pub mod homa_ir;
pub mod ideal_body_weight;
pub mod ipi;
pub mod ipss;
pub mod iss_myeloma;
pub mod isth_overt_dic;
pub mod jackson_pollock_skinfold;
pub mod khorana;
pub mod kocher_criteria;
pub mod ldl_cholesterol;
pub mod lights_criteria;
pub mod lrinec;
pub mod lund_browder;
pub mod mallampati;
pub mod map;
pub mod max_heart_rate;
pub mod mean_airway_pressure;
pub mod meld;
pub mod meld_3;
pub mod modified_rankin;
pub mod mrc_dyspnoea;
mod neonatal;
pub mod news2;
pub mod nexus;
pub mod nhfs;
pub mod nihss;
pub mod npi;
pub mod nyha;
pub mod one_rep_max;
pub mod orbit;
pub mod ottawa_ankle;
pub mod ottawa_knee;
pub mod oxygenation_index;
pub mod padua;
pub mod parkland;
pub mod pasi;
pub mod pecarn_head_injury;
pub mod pediatric_gcs;
pub mod perc;
pub mod pesi;
pub mod phq9;
pub mod pitt_bacteraemia;
pub mod protein_target;
pub mod psa_density;
pub mod psi_port;
pub mod qdiabetes;
pub mod qfracture;
pub mod qrisk3;
pub mod qsofa;
pub mod qtc;
pub mod r_iss_myeloma;
pub mod rai;
pub mod ranson;
pub mod rass;
pub mod rcri;
pub mod relative_fat_mass;
pub mod rockall;
pub mod rosier;
pub mod serum_osmolality;
pub mod shock_index;
pub mod skeletal_muscle_mass_index;
pub mod sodium_correction_rate;
pub mod sofa;
pub mod timi;
pub mod transferrin_saturation;
pub mod truelove_witts;
pub mod uacr;
pub mod ukeld;
pub mod waist_to_height_ratio;
pub mod waist_to_hip_ratio;
pub mod waterlow;
pub mod wells_dvt;
pub mod wells_pe;
pub mod wilks;
pub mod winters_formula;
