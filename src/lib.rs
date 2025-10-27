mod ffi;

pub mod constants;
pub mod model;
pub mod species;

pub use constants::*;
pub use model::*;
pub use species::*;

/// result alias so everything just returns boxed errors.
pub type KIMResult<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(Debug)]
pub struct KIMError(pub String); // for {:?}

impl std::fmt::Display for KIMError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for KIMError {}

pub(crate) fn log_error(msg: impl Into<String>) -> Box<dyn std::error::Error> {
    Box::new(KIMError(msg.into()))
}
