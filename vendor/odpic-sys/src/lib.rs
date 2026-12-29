#![doc = include_str!("../README.md")]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

pub mod blocking;
pub mod dpi_impl;

include!("bindings.rs");
#[cfg(not(feature = "separate_blocking"))]
include!("bindings_blocking.rs");

/// Cobaltite: a hash of the sources of ODPI-C, from `build.rs`.
pub const ODPI_SOURCES: &str = env!("ODPI_SOURCES");
