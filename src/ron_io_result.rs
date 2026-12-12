use crate::ron_io_error::RonIoError;

pub type RonIoResult<T> = Result<T, RonIoError>;
