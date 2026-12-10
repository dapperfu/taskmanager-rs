//! Rust Task Manager library.
//! Implements: SSS001

pub mod app;
pub mod backend;
pub mod cli;
pub mod config;
pub mod error;
pub mod model;
pub mod parse;
pub mod sampler;
pub mod ui;

pub use cli::VERSION;
