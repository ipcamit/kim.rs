use std::os::raw::{c_char, c_double, c_int, c_void};

#[link(name = "kim-api")]
unsafe extern "C" {
    pub fn KIM_Numbering_FromString(name: *const c_char) -> c_int;
    pub fn KIM_Numbering_ToString(value: c_int) -> *const c_char;

    pub fn KIM_LengthUnit_FromString(name: *const c_char) -> c_int;
    pub fn KIM_LengthUnit_ToString(value: c_int) -> *const c_char;

    pub fn KIM_EnergyUnit_FromString(name: *const c_char) -> c_int;
    pub fn KIM_EnergyUnit_ToString(value: c_int) -> *const c_char;

    pub fn KIM_ChargeUnit_FromString(name: *const c_char) -> c_int;
    pub fn KIM_ChargeUnit_ToString(value: c_int) -> *const c_char;

    pub fn KIM_TemperatureUnit_FromString(name: *const c_char) -> c_int;

    pub fn KIM_TimeUnit_FromString(name: *const c_char) -> c_int;

    pub fn KIM_ComputeArgumentName_FromString(name: *const c_char) -> c_int;
    pub fn KIM_ComputeArgumentName_ToString(value: c_int) -> *const c_char;

    pub fn KIM_ComputeCallbackName_FromString(name: *const c_char) -> c_int;

    pub fn KIM_LanguageName_FromString(name: *const c_char) -> c_int;

    pub fn KIM_SupportStatus_FromString(name: *const c_char) -> c_int;

    pub fn KIM_Model_Create(
        numbering: c_int,
        length_unit: c_int,
        energy_unit: c_int,
        charge_unit: c_int,
        temperature_unit: c_int,
        time_unit: c_int,
        model_name: *const c_char,
        units_accepted: *mut c_int,
        model: *mut *mut c_void,
    ) -> c_int;

    pub fn KIM_Model_Destroy(model: *mut *mut c_void);

    pub fn KIM_Model_ComputeArgumentsCreate(
        model: *mut c_void,
        args: *mut *mut c_void,
    ) -> c_int;

    pub fn KIM_Model_ComputeArgumentsDestroy(
        model: *mut c_void,
        args: *mut *mut c_void,
    ) -> c_int;

    pub fn KIM_Model_GetInfluenceDistance(model: *mut c_void, distance: *mut c_double);

    pub fn KIM_Model_GetNeighborListPointers(
        model: *mut c_void,
        n_lists: *mut c_int,
        cutoffs: *mut *mut c_double,
        will_not_request: *mut *mut c_int,
    );

    pub fn KIM_ComputeArguments_GetArgumentSupportStatus(
        args: *mut c_void,
        arg_name: c_int,
        status: *mut c_int,
    );

    pub fn KIM_ComputeArguments_SetArgumentPointerInteger(
        args: *mut c_void,
        arg_name: c_int,
        ptr: *mut c_int,
    ) -> c_int;

    pub fn KIM_ComputeArguments_SetArgumentPointerDouble(
        args: *mut c_void,
        arg_name: c_int,
        ptr: *mut c_double,
    ) -> c_int;

    pub fn KIM_Model_Compute(model: *mut c_void, args: *mut c_void) -> c_int;

    pub fn KIM_ComputeArguments_SetCallbackPointer(
        args: *mut c_void,
        callback: c_int,
        language: c_int,
        func_ptr: *mut c_void,
        data_ptr: *mut c_void,
    ) -> c_int;

    pub fn KIM_SpeciesName_FromString(name: *const c_char) -> c_int;
    pub fn KIM_SpeciesName_ToString(value: c_int) -> *const c_char;
    pub fn KIM_SpeciesName_Known(value: c_int) -> c_int;
    pub fn KIM_SpeciesName_Equal(lhs: c_int, rhs: c_int) -> c_int;
    pub fn KIM_SpeciesName_NotEqual(lhs: c_int, rhs: c_int) -> c_int;

    pub fn KIM_Model_GetSpeciesSupportAndCode(
        model: *mut c_void,
        species: c_int,
        supported: *mut c_int,
        code: *mut c_int,
    ) -> c_int;
}
