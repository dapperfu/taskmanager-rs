//! Typed errors for collection and process actions.
//! Implements: SSS025

use std::io;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnavailableReason {
    NoBaseline,
    Permission,
    NotFound,
    Malformed,
    CounterReset,
    ZeroElapsed,
    Unsupported,
    TimedOut,
    Other(String),
}

impl std::fmt::Display for UnavailableReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoBaseline => write!(f, "no baseline yet"),
            Self::Permission => write!(f, "permission denied"),
            Self::NotFound => write!(f, "not found"),
            Self::Malformed => write!(f, "malformed data"),
            Self::CounterReset => write!(f, "counter reset"),
            Self::ZeroElapsed => write!(f, "zero elapsed time"),
            Self::Unsupported => write!(f, "unsupported"),
            Self::TimedOut => write!(f, "timed out"),
            Self::Other(s) => write!(f, "{s}"),
        }
    }
}

#[derive(Debug, Error)]
pub enum CollectError {
    #[error("io: {0}")]
    Io(#[from] io::Error),
    #[error("{0}")]
    Message(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionError {
    Protected,
    IdentityMismatch,
    Exited,
    Permission,
    Unsupported,
    Busy,
    Invalid(String),
    Os(i32, String),
}

impl std::fmt::Display for ActionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Protected => write!(f, "protected process"),
            Self::IdentityMismatch => write!(f, "process identity changed"),
            Self::Exited => write!(f, "process exited"),
            Self::Permission => write!(f, "permission denied"),
            Self::Unsupported => write!(f, "pidfd unsupported"),
            Self::Busy => write!(f, "action queue full"),
            Self::Invalid(s) => write!(f, "{s}"),
            Self::Os(code, s) => write!(f, "os error {code}: {s}"),
        }
    }
}

impl std::error::Error for ActionError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionOutcome {
    /// The kernel accepted the signal. This is not observed exit.
    SignalAccepted,
}
