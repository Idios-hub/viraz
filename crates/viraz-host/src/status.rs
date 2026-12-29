/// A truthful snapshot of the bootstrap host's current availability.
///
/// This is intentionally not a product-readiness or platform-support claim.
/// Nodecode remains disabled until the current OS has passed its isolation gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostStatus {
    version: &'static str,
}

impl HostStatus {
    /// Return the status for this compiled host binary.
    pub const fn current() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION"),
        }
    }

    /// Return the compiled package version.
    pub const fn version(&self) -> &'static str {
        self.version
    }

    /// Render a human-readable diagnostic snapshot.
    pub fn to_text(self) -> String {
        format!(
            "Viraz Host {}\nHost: bootstrap ready\nNodecode: disabled\nReason: platform_isolation_not_verified\nInteractive model sessions: disabled",
            self.version
        )
    }

    /// Render the stable v1 diagnostic envelope as JSON.
    pub fn to_json(self) -> String {
        format!(
            concat!(
                "{{\n",
                "  \"schema_version\": 1,\n",
                "  \"host\": {{\n",
                "    \"state\": \"bootstrap_ready\",\n",
                "    \"version\": \"{}\"\n",
                "  }},\n",
                "  \"nodecode\": {{\n",
                "    \"state\": \"disabled\",\n",
                "    \"reason\": \"platform_isolation_not_verified\",\n",
                "    \"interactive_sessions_enabled\": false\n",
                "  }}\n",
                "}}"
            ),
            self.version
        )
    }
}

#[cfg(test)]
mod tests {
    use super::HostStatus;

    #[test]
    fn status_never_claims_nodecode_is_available() {
        let status = HostStatus::current();

        assert!(status.to_text().contains("Nodecode: disabled"));
        assert!(
            status
                .to_text()
                .contains("Interactive model sessions: disabled")
        );
        assert!(
            status
                .to_json()
                .contains("\"interactive_sessions_enabled\": false")
        );
        assert!(status.to_json().contains("\"state\": \"disabled\""));
    }
}
