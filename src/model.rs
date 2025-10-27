use std::ffi::CString;
use std::os::raw::{c_double, c_int, c_void};

use crate::constants::{
    ComputeArgumentName, ComputeCallbackName, LanguageName, Numbering, SupportStatus, UnitStyle,
};
use crate::{ffi, log_error, KIMResult};

pub struct Model {
    ptr: *mut c_void,
}

impl Model {
    pub fn create(
        numbering: Numbering,
        units: &UnitStyle,
        model_name: &str,
    ) -> KIMResult<(Self, bool)> {
        let _name = CString::new(model_name);
        let name = match _name {
            Ok(str) => str,
            Err(_) => {
                let err = log_error("KIM_Model_Create: model name improper");
                return Err(err);
            }
        };

        let mut accepted = 0;
        let mut raw_model: *mut c_void = std::ptr::null_mut();

        let status = unsafe {
            ffi::KIM_Model_Create(
                numbering as c_int,
                units.length as c_int,
                units.energy as c_int,
                units.charge as c_int,
                units.temperature as c_int,
                units.time as c_int,
                name.as_ptr(),
                &mut accepted,
                &mut raw_model,
            )
        };

        if status != 0 {
            return Err(log_error(format!(
                "KIM_Model_Create returned error code {}",
                status
            )));
        }

        if raw_model.is_null() {
            let err = log_error("KIM_Model_Create: returned model pointer was null");
            return Err(err);
        }

        return Ok((Self { ptr: raw_model }, accepted != 0));
    }

    pub fn influence_distance(&self) -> KIMResult<f64> {
        let mut distance = 0.0f64;
        unsafe { ffi::KIM_Model_GetInfluenceDistance(self.ptr, &mut distance) };
        return Ok(distance);
    }

    pub fn compute(&self, args: &ComputeArguments) -> KIMResult<()> {
        let status = unsafe { ffi::KIM_Model_Compute(self.ptr, args.ptr) };
        if status == 0 {
            return Ok(());
        } else {
            let err =
                log_error(format!("KIM_Model_Compute returned error code {}", status));
            return Err(err);
        }
    }

    pub fn neighbor_list_info(&self) -> KIMResult<Option<NeighborListInfo>> {
        let mut count: c_int = 0;
        let mut cutoffs_ptr: *mut c_double = std::ptr::null_mut();
        let mut flags_ptr: *mut c_int = std::ptr::null_mut();

        unsafe {
            ffi::KIM_Model_GetNeighborListPointers(
                self.ptr,
                &mut count,
                &mut cutoffs_ptr,
                &mut flags_ptr,
            );
        }

        if count <= 0 {
            return Ok(None);
        }

        if cutoffs_ptr.is_null() || flags_ptr.is_null() {
            let err =
                log_error("KIM_Model_GetNeighborListPointers returned null pointers");
            return Err(err);
        }

        let len = count as usize;
        let cutoffs = unsafe { std::slice::from_raw_parts(cutoffs_ptr, len) }.to_vec();
        let will_not_request = unsafe { std::slice::from_raw_parts(flags_ptr, len) }
            .iter()
            .map(|&v| v != 0)
            .collect();

        return Ok(Some(NeighborListInfo {
            count,
            cutoffs,
            will_not_request,
        }));
    }

    pub fn as_ptr(&self) -> *mut c_void {
        return self.ptr;
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe { ffi::KIM_Model_Destroy(&mut self.ptr) };
            self.ptr = std::ptr::null_mut();
        }
    }
}

pub struct NeighborListInfo {
    pub count: c_int,
    pub cutoffs: Vec<f64>,
    pub will_not_request: Vec<bool>,
}

pub struct ComputeArguments {
    pub(crate) ptr: *mut c_void,
    model_ptr: *mut c_void,
}

impl ComputeArguments {
    pub fn new(model: &Model) -> KIMResult<Self> {
        let mut raw_args: *mut c_void = std::ptr::null_mut();
        let status =
            unsafe { ffi::KIM_Model_ComputeArgumentsCreate(model.ptr, &mut raw_args) };

        if status != 0 {
            return Err(log_error(format!(
                "KIM_Model_ComputeArgumentsCreate returned error code {}",
                status
            )));
        }

        if raw_args.is_null() {
            let err =
                log_error("KIM_Model_ComputeArgumentsCreate: returned pointer was null");
            return Err(err);
        }

        return Ok(Self {
            ptr: raw_args,
            model_ptr: model.ptr,
        });
    }

    pub fn argument_support_status(
        &self,
        name: ComputeArgumentName,
    ) -> KIMResult<SupportStatus> {
        let mut status: c_int = 0;
        unsafe {
            ffi::KIM_ComputeArguments_GetArgumentSupportStatus(
                self.ptr,
                name as c_int,
                &mut status,
            );
        }

        match SupportStatus::from_raw(status) {
            Some(result) => return Ok(result),
            None => {
                let err = log_error(format!(
                "KIM_ComputeArguments_GetArgumentSupportStatus: unknown status value {}",
                status
            ));
                return Err(err);
            }
        }
    }

    pub fn set_argument_pointer_i32(
        &self,
        name: ComputeArgumentName,
        data: &mut [i32],
    ) -> KIMResult<()> {
        let status = unsafe {
            ffi::KIM_ComputeArguments_SetArgumentPointerInteger(
                self.ptr,
                name as c_int,
                data.as_mut_ptr(),
            )
        };

        if status == 0 {
            return Ok(());
        } else {
            let err = log_error(format!(
                "KIM_ComputeArguments_SetArgumentPointerInteger returned error code {}",
                status
            ));
            return Err(err);
        }
    }

    pub fn set_argument_pointer_f64(
        &self,
        name: ComputeArgumentName,
        data: &mut [f64],
    ) -> KIMResult<()> {
        let status = unsafe {
            ffi::KIM_ComputeArguments_SetArgumentPointerDouble(
                self.ptr,
                name as c_int,
                data.as_mut_ptr(),
            )
        };

        if status == 0 {
            return Ok(());
        } else {
            let err = log_error(format!(
                "KIM_ComputeArguments_SetArgumentPointerDouble returned error code {}",
                status
            ));
            return Err(err);
        }
    }

    pub unsafe fn set_argument_pointer_i32_raw(
        &self,
        name: ComputeArgumentName,
        ptr: *mut c_int,
    ) -> KIMResult<()> {
        let status = unsafe {
            ffi::KIM_ComputeArguments_SetArgumentPointerInteger(self.ptr, name as c_int, ptr)
        };
        if status == 0 {
            return Ok(());
        } else {
            let err = log_error(format!(
                "KIM_ComputeArguments_SetArgumentPointerInteger returned error code {}",
                status
            ));
            return Err(err);
        }
    }

    pub unsafe fn set_argument_pointer_f64_raw(
        &self,
        name: ComputeArgumentName,
        ptr: *mut c_double,
    ) -> KIMResult<()> {
        let status = unsafe {
            ffi::KIM_ComputeArguments_SetArgumentPointerDouble(self.ptr, name as c_int, ptr)
        };
        if status == 0 {
            return Ok(());
        } else {
            let err = log_error(format!(
                "KIM_ComputeArguments_SetArgumentPointerDouble returned error code {}",
                status
            ));
            return Err(err);
        }
    }

    pub unsafe fn set_callback_pointer(
        &self,
        callback: ComputeCallbackName,
        language: LanguageName,
        func_ptr: *mut c_void,
        data_ptr: *mut c_void,
    ) -> KIMResult<()> {
        let status = unsafe {
            ffi::KIM_ComputeArguments_SetCallbackPointer(
                self.ptr,
                callback as c_int,
                language as c_int,
                func_ptr,
                data_ptr,
            )
        };

        if status == 0 {
            return Ok(());
        } else {
            let err = log_error(format!(
                "KIM_ComputeArguments_SetCallbackPointer returned error code {}",
                status
            ));
            return Err(err);
        }
    }

    pub fn as_ptr(&self) -> *mut c_void {
        return self.ptr;
    }
}

impl Drop for ComputeArguments {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                let status =
                    ffi::KIM_Model_ComputeArgumentsDestroy(self.model_ptr, &mut self.ptr);
                debug_assert_eq!(
                    status, 0,
                    "KIM_Model_ComputeArgumentsDestroy returned error code {}",
                    status
                );
            }
            self.ptr = std::ptr::null_mut();
        }
    }
}
