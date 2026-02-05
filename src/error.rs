use std::{io, num};

use thiserror::Error;

#[derive(Error, Debug)]
pub enum NarouError {
    #[cfg(feature = "reqwest")]
    #[error("request failed: {0}")]
    Reqwest(#[from] reqwest::Error),

    #[cfg(feature = "reqwest")]
    #[error("decompression failed: {0}")]
    Io(#[from] io::Error),

    #[error("invalid {enum_name} value: {value}")]
    InvalidEnumValue {
        enum_name: &'static str,
        value: String,
    },

    #[error("invalid date format recieved \"{recieved}\" expected format \"{format}\"")]
    DateFormatError {
        recieved: String,
        format: &'static str,
    },

    #[error("date conversion error: {0}")]
    DateConversionError(&'static str),

    #[error("date range error: {0}")]
    DateRangeError(&'static str),

    #[error("{0}")]
    ParseIntError(#[from] num::ParseIntError),

    #[error("u64 too large to convert to i64")]
    I64ConversionError,

    #[error("int range error: {0}")]
    IntRangeError(&'static str),

    #[error("{0}")]
    Other(String),
}
