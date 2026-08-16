//! Shared domain types and business rules.

use serde::Serialize;

/// The starter's health check payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HealthStatus {
    pub status: &'static str,
}

impl Default for HealthStatus {
    fn default() -> Self {
        Self { status: "ok" }
    }
}
