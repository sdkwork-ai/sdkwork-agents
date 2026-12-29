//! Typed automation errors shared by the domain, store, and HTTP layers.

use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutomationError {
    /// Input or stored-value validation failure.
    Validation(String),
    /// Requested automation task, run, or approval does not exist in scope.
    NotFound(String),
    /// Optimistic revision, generation, status, or idempotency conflict.
    Conflict(String),
    /// Authorization or policy refusal.
    Forbidden(String),
    /// Persistence or infrastructure failure.
    Store(String),
}

impl AutomationError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound(message.into())
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Conflict(message.into())
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::Forbidden(message.into())
    }

    pub fn store(message: impl Into<String>) -> Self {
        Self::Store(message.into())
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::Validation(_) => "invalid_automation_input",
            Self::NotFound(_) => "automation_not_found",
            Self::Conflict(_) => "automation_conflict",
            Self::Forbidden(_) => "automation_forbidden",
            Self::Store(_) => "automation_store_unavailable",
        }
    }
}

impl Display for AutomationError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Validation(message)
            | Self::NotFound(message)
            | Self::Conflict(message)
            | Self::Forbidden(message)
            | Self::Store(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for AutomationError {}
