//! RON file and string deserialization with file serialization for Serde-compatible Rust types.
//!
//! # Example
//!
//! ```
//! use bezotcorp_ron::io::read_ron_str;
//!
//! let value: u32 = read_ron_str("42").unwrap();
//!
//! assert_eq!(value, 42);
//! ```

pub mod io;
pub mod ron_io_error;
pub mod ron_io_result;
