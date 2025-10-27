use std::collections::HashMap;
use std::ffi::{CStr, CString};

use crate::model::Model;
use crate::{ffi, log_error, KIMResult};

pub const SPECIES_SYMBOLS: &[&str] = &[
    "electron", "H", "He", "Li", "Be", "B", "C", "N", "O", "F", "Ne", "Na", "Mg", "Al", "Si",
    "P", "S", "Cl", "Ar", "K", "Ca", "Sc", "Ti", "V", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn",
    "Ga", "Ge", "As", "Se", "Br", "Kr", "Rb", "Sr", "Y", "Zr", "Nb", "Mo", "Tc", "Ru", "Rh",
    "Pd", "Ag", "Cd", "In", "Sn", "Sb", "Te", "I", "Xe", "Cs", "Ba", "La", "Ce", "Pr", "Nd",
    "Pm", "Sm", "Eu", "Gd", "Tb", "Dy", "Ho", "Er", "Tm", "Yb", "Lu", "Hf", "Ta", "W", "Re",
    "Os", "Ir", "Pt", "Au", "Hg", "Tl", "Pb", "Bi", "Po", "At", "Rn", "Fr", "Ra", "Ac", "Th",
    "Pa", "U", "Np", "Pu", "Am", "Cm", "Bk", "Cf", "Es", "Fm", "Md", "No", "Lr", "Rf", "Db",
    "Sg", "Bh", "Hs", "Mt", "Ds", "Rg", "Cn", "Nh", "Fl", "Mc", "Lv", "Ts", "Og",
];

fn make_cstring(value: &str, context: &str) -> KIMResult<CString> {
    match CString::new(value) {
        Ok(result) => return Ok(result),
        Err(_) => {
            let err = log_error(format!("{context}: input string had an interior NUL byte"));
            return Err(err);
        }
    }
}

pub fn species_number(symbol: &str) -> KIMResult<i32> {
    let c_name = match make_cstring(symbol, "KIM_SpeciesName_FromString") {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let code = unsafe { ffi::KIM_SpeciesName_FromString(c_name.as_ptr()) };

    if species_name_known(code) {
        return Ok(code);
    } else {
        let err = log_error(format!(
            "KIM_SpeciesName_FromString: unknown species '{symbol}'"
        ));
        return Err(err);
    }
}

pub fn species_symbol(code: i32) -> KIMResult<String> {
    let ptr = unsafe { ffi::KIM_SpeciesName_ToString(code) };
    if ptr.is_null() {
        let err = log_error(format!(
            "KIM_SpeciesName_ToString: null pointer for code {}",
            code
        ));
        return Err(err);
    }
    let c_str = unsafe { CStr::from_ptr(ptr) };
    match c_str.to_str() {
        Ok(value) => return Ok(value.to_string()),
        Err(_) => {
            let err = log_error("KIM_SpeciesName_ToString: failed to decode UTF-8");
            return Err(err);
        }
    }
}

pub fn species_name_known(code: i32) -> bool {
    unsafe { ffi::KIM_SpeciesName_Known(code) != 0 }
}

pub fn species_name_equal(lhs: i32, rhs: i32) -> bool {
    unsafe { ffi::KIM_SpeciesName_Equal(lhs, rhs) != 0 }
}

pub fn species_name_not_equal(lhs: i32, rhs: i32) -> bool {
    unsafe { ffi::KIM_SpeciesName_NotEqual(lhs, rhs) != 0 }
}

pub fn model_species_support_and_code(
    model: &Model,
    species: i32,
) -> KIMResult<(bool, i32)> {
    let mut supported = 0;
    let mut code = 0;

    let status = unsafe {
        ffi::KIM_Model_GetSpeciesSupportAndCode(
            model.as_ptr(),
            species,
            &mut supported,
            &mut code,
        )
    };

    if status != 0 {
        let err = log_error(format!(
            "KIM_Model_GetSpeciesSupportAndCode returned error code {}",
            status
        ));
        return Err(err);
    }

    return Ok((supported != 0, code));
}

pub fn get_species_codes_from_model(
    model: &Model,
    symbols: &[&str],
) -> KIMResult<Vec<i32>> {
    let mut result = Vec::with_capacity(symbols.len());

    for (idx, &symbol) in symbols.iter().enumerate() {
        let species_name = match species_number(symbol) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let (supported, code) = match model_species_support_and_code(model, species_name) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if !supported {
            return Err(log_error(format!(
                "Species '{symbol}' at index {idx} is not supported by this model"
            )));
        }
        result.push(code);
    }

    return Ok(result);
}

pub fn get_unique_species_map(
    model: &Model,
    symbols: &[&str],
) -> KIMResult<HashMap<String, i32>> {
    let mut map = HashMap::new();

    for &symbol in symbols.iter() {
        if map.contains_key(symbol) {
            continue;
        }
        let species_name = match species_number(symbol) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let (supported, code) = match model_species_support_and_code(model, species_name) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if !supported {
            return Err(log_error(format!(
                "Species '{symbol}' is not supported by this model"
            )));
        }
        map.insert(symbol.to_string(), code);
    }

    return Ok(map);
}

pub fn get_supported_species_symbol_map(
    model: &Model,
) -> KIMResult<HashMap<String, i32>> {
    let mut map = HashMap::new();

    for &symbol in SPECIES_SYMBOLS.iter() {
        let species_name = match species_number(symbol) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let (supported, code) = match model_species_support_and_code(model, species_name) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if supported {
            map.insert(symbol.to_string(), code);
        }
    }

    return Ok(map);
}

pub fn get_supported_species_number_map(
    model: &Model,
) -> KIMResult<HashMap<i32, i32>> {
    let mut map = HashMap::new();

    for &symbol in SPECIES_SYMBOLS.iter() {
        let species_name = match species_number(symbol) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let (supported, code) = match model_species_support_and_code(model, species_name) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if supported {
            if let Some(number) = species_to_atomic_number(symbol) {
                map.insert(number, code);
            }
        }
    }

    return Ok(map);
}

pub fn species_to_atomic_number(symbol: &str) -> Option<i32> {
    return SPECIES_SYMBOLS
        .iter()
        .position(|&s| s.eq_ignore_ascii_case(symbol))
        .map(|idx| (idx as i32) - 1);
}
