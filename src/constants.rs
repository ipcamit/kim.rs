use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use crate::{ffi, log_error, KIMResult};

fn make_cstring(value: &str, context: &str) -> KIMResult<CString> {
    match CString::new(value) {
        Ok(result) => return Ok(result),
        Err(_) => {
            let err = log_error(format!("{context}: input string had an interior NUL byte"));
            return Err(err);
        }
    }
}

fn string_from_ptr(ptr: *const c_char, context: &str) -> KIMResult<String> {
    if ptr.is_null() {
        let err = log_error(format!("{context}: API returned a null pointer"));
        return Err(err);
    }
    let c_str = unsafe { CStr::from_ptr(ptr) };
    match c_str.to_str() {
        Ok(value) => return Ok(value.to_string()),
        Err(_) => {
            let err = log_error(format!("{context}: could not decode UTF-8 string"));
            return Err(err);
        }
    }
}

macro_rules! impl_enum {
    ($name:ident { $($variant:ident = $value:expr),* $(,)? }) => {
        #[repr(i32)]
        #[derive(Debug, Copy, Clone, PartialEq, Eq)]
        pub enum $name {
            $($variant = $value),*
        }

        impl $name {
            pub fn from_raw(value: i32) -> Option<Self> {
                match value {
                    $( $value => Some(Self::$variant), )*
                    _ => None,
                }
            }
        }
    };
}

impl_enum!(Numbering {
    ZeroBased = 0,
    OneBased = 1,
});

impl_enum!(LengthUnit {
    A = 1,
    Bohr = 2,
    Cm = 3,
    M = 4,
    Nm = 5,
});

impl_enum!(EnergyUnit {
    AmuA2PerPs2 = 1,
    Erg = 2,
    Ev = 3,
    Hartree = 4,
    Joule = 5,
    KcalPerMol = 6,
});

impl_enum!(ChargeUnit {
    Coulomb = 1,
    ElectronCharge = 2,
    StatCoulomb = 3,
});

impl_enum!(TemperatureUnit { Kelvin = 1 });

impl_enum!(TimeUnit {
    Femtosecond = 1,
    Picosecond = 2,
    Nanosecond = 3,
    Second = 4,
});

impl_enum!(ComputeArgumentName {
    NumberOfParticles = 0,
    ParticleSpeciesCodes = 1,
    ParticleContributing = 2,
    Coordinates = 3,
    PartialEnergy = 4,
    PartialForces = 5,
    PartialParticleEnergy = 6,
    PartialVirial = 7,
    PartialParticleVirial = 8,
});

impl_enum!(ComputeCallbackName {
    GetNeighborList = 0,
    ProcessDedrTerm = 1,
    ProcessD2Edr2Term = 2,
});

impl_enum!(LanguageName {
    Cpp = 0,
    C = 1,
    Fortran = 2,
});

impl_enum!(SupportStatus {
    NotSupported = 1,
    Required = 2,
    Optional = 3,
});

pub fn get_numbering(name: &str) -> KIMResult<Numbering> {
    let c_name = match make_cstring(name, "KIM_Numbering_FromString") {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let value = unsafe { ffi::KIM_Numbering_FromString(c_name.as_ptr()) };
    match Numbering::from_raw(value) {
        Some(result) => return Ok(result),
        None => {
            let err = log_error(format!(
                "KIM_Numbering_FromString: unknown numbering value {value}"
            ));
            return Err(err);
        }
    }
}

pub fn numbering_to_string(value: Numbering) -> KIMResult<String> {
    let ptr = unsafe { ffi::KIM_Numbering_ToString(value as i32) };
    let value = match string_from_ptr(ptr, "KIM_Numbering_ToString") {
        Ok(result) => result,
        Err(err) => return Err(err),
    };
    return Ok(value);
}

pub fn get_length_unit(name: &str) -> KIMResult<LengthUnit> {
    let c_name = match make_cstring(name, "KIM_LengthUnit_FromString") {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let value = unsafe { ffi::KIM_LengthUnit_FromString(c_name.as_ptr()) };
    match LengthUnit::from_raw(value) {
        Some(result) => return Ok(result),
        None => {
            let err = log_error(format!(
                "KIM_LengthUnit_FromString: unknown length unit {value}"
            ));
            return Err(err);
        }
    }
}

pub fn length_unit_to_string(value: LengthUnit) -> KIMResult<String> {
    let ptr = unsafe { ffi::KIM_LengthUnit_ToString(value as i32) };
    let value = match string_from_ptr(ptr, "KIM_LengthUnit_ToString") {
        Ok(result) => result,
        Err(err) => return Err(err),
    };
    return Ok(value);
}

pub fn get_energy_unit(name: &str) -> KIMResult<EnergyUnit> {
    let c_name = match make_cstring(name, "KIM_EnergyUnit_FromString") {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let value = unsafe { ffi::KIM_EnergyUnit_FromString(c_name.as_ptr()) };
    match EnergyUnit::from_raw(value) {
        Some(result) => return Ok(result),
        None => {
            let err = log_error(format!(
                "KIM_EnergyUnit_FromString: unknown energy unit {value}"
            ));
            return Err(err);
        }
    }
}

pub fn energy_unit_to_string(value: EnergyUnit) -> KIMResult<String> {
    let ptr = unsafe { ffi::KIM_EnergyUnit_ToString(value as i32) };
    let value = match string_from_ptr(ptr, "KIM_EnergyUnit_ToString") {
        Ok(result) => result,
        Err(err) => return Err(err),
    };
    return Ok(value);
}

pub fn get_charge_unit(name: &str) -> KIMResult<ChargeUnit> {
    let c_name = match make_cstring(name, "KIM_ChargeUnit_FromString") {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let value = unsafe { ffi::KIM_ChargeUnit_FromString(c_name.as_ptr()) };
    match ChargeUnit::from_raw(value) {
        Some(result) => return Ok(result),
        None => {
            let err = log_error(format!(
                "KIM_ChargeUnit_FromString: unknown charge unit {value}"
            ));
            return Err(err);
        }
    }
}

pub fn charge_unit_to_string(value: ChargeUnit) -> KIMResult<String> {
    let ptr = unsafe { ffi::KIM_ChargeUnit_ToString(value as i32) };
    let value = match string_from_ptr(ptr, "KIM_ChargeUnit_ToString") {
        Ok(result) => result,
        Err(err) => return Err(err),
    };
    return Ok(value);
}

pub fn get_temperature_unit(name: &str) -> KIMResult<TemperatureUnit> {
    let c_name = match make_cstring(name, "KIM_TemperatureUnit_FromString") {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let value = unsafe { ffi::KIM_TemperatureUnit_FromString(c_name.as_ptr()) };
    match TemperatureUnit::from_raw(value) {
        Some(result) => return Ok(result),
        None => {
            let err = log_error(format!(
                "KIM_TemperatureUnit_FromString: unknown temperature unit {value}"
            ));
            return Err(err);
        }
    }
}

pub fn get_time_unit(name: &str) -> KIMResult<TimeUnit> {
    let c_name = match make_cstring(name, "KIM_TimeUnit_FromString") {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let value = unsafe { ffi::KIM_TimeUnit_FromString(c_name.as_ptr()) };
    match TimeUnit::from_raw(value) {
        Some(result) => return Ok(result),
        None => {
            let err = log_error(format!(
                "KIM_TimeUnit_FromString: unknown time unit {value}"
            ));
            return Err(err);
        }
    }
}

pub fn get_compute_argument_name(name: &str) -> KIMResult<ComputeArgumentName> {
    let c_name = match make_cstring(name, "KIM_ComputeArgumentName_FromString") {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let value = unsafe { ffi::KIM_ComputeArgumentName_FromString(c_name.as_ptr()) };
    match ComputeArgumentName::from_raw(value) {
        Some(result) => return Ok(result),
        None => {
            let err = log_error(format!(
                "KIM_ComputeArgumentName_FromString: unknown argument name {value}"
            ));
            return Err(err);
        }
    }
}

pub fn compute_argument_name_to_string(value: ComputeArgumentName) -> KIMResult<String> {
    let ptr = unsafe { ffi::KIM_ComputeArgumentName_ToString(value as i32) };
    let value = match string_from_ptr(ptr, "KIM_ComputeArgumentName_ToString") {
        Ok(result) => result,
        Err(err) => return Err(err),
    };
    return Ok(value);
}

pub fn get_compute_callback_name(name: &str) -> KIMResult<ComputeCallbackName> {
    let c_name = match make_cstring(name, "KIM_ComputeCallbackName_FromString") {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let value = unsafe { ffi::KIM_ComputeCallbackName_FromString(c_name.as_ptr()) };
    match ComputeCallbackName::from_raw(value) {
        Some(result) => return Ok(result),
        None => {
            let err = log_error(format!(
                "KIM_ComputeCallbackName_FromString: unknown callback name {value}"
            ));
            return Err(err);
        }
    }
}

pub fn get_language_name(name: &str) -> KIMResult<LanguageName> {
    let c_name = match make_cstring(name, "KIM_LanguageName_FromString") {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let value = unsafe { ffi::KIM_LanguageName_FromString(c_name.as_ptr()) };
    match LanguageName::from_raw(value) {
        Some(result) => return Ok(result),
        None => {
            let err = log_error(format!(
                "KIM_LanguageName_FromString: unknown language name {value}"
            ));
            return Err(err);
        }
    }
}

pub fn get_support_status(name: &str) -> KIMResult<SupportStatus> {
    let c_name = match make_cstring(name, "KIM_SupportStatus_FromString") {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let value = unsafe { ffi::KIM_SupportStatus_FromString(c_name.as_ptr()) };
    match SupportStatus::from_raw(value) {
        Some(result) => return Ok(result),
        None => {
            let err = log_error(format!(
                "KIM_SupportStatus_FromString: unknown support status {value}"
            ));
            return Err(err);
        }
    }
}

#[derive(Debug, Clone)]
pub struct UnitStyle {
    pub length: LengthUnit,
    pub energy: EnergyUnit,
    pub charge: ChargeUnit,
    pub temperature: TemperatureUnit,
    pub time: TimeUnit,
}

#[derive(Debug, Copy, Clone)]
pub enum UnitStylePreset {
    Metal,
    Real,
    Si,
    Cgs,
    Electron,
}

pub fn lammps_style_units(preset: UnitStylePreset) -> UnitStyle {
    match preset {
        UnitStylePreset::Metal => UnitStyle {
            length: LengthUnit::A,
            energy: EnergyUnit::Ev,
            charge: ChargeUnit::ElectronCharge,
            temperature: TemperatureUnit::Kelvin,
            time: TimeUnit::Picosecond,
        },
        UnitStylePreset::Real => UnitStyle {
            length: LengthUnit::A,
            energy: EnergyUnit::KcalPerMol,
            charge: ChargeUnit::ElectronCharge,
            temperature: TemperatureUnit::Kelvin,
            time: TimeUnit::Femtosecond,
        },
        UnitStylePreset::Si => UnitStyle {
            length: LengthUnit::M,
            energy: EnergyUnit::Joule,
            charge: ChargeUnit::Coulomb,
            temperature: TemperatureUnit::Kelvin,
            time: TimeUnit::Second,
        },
        UnitStylePreset::Cgs => UnitStyle {
            length: LengthUnit::Cm,
            energy: EnergyUnit::Erg,
            charge: ChargeUnit::StatCoulomb,
            temperature: TemperatureUnit::Kelvin,
            time: TimeUnit::Second,
        },
        UnitStylePreset::Electron => UnitStyle {
            length: LengthUnit::Bohr,
            energy: EnergyUnit::Hartree,
            charge: ChargeUnit::ElectronCharge,
            temperature: TemperatureUnit::Kelvin,
            time: TimeUnit::Femtosecond,
        },
    }
}
