//! Source provenance attached to retrieved records and exports.

use jiff::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::access::AccessPolicy;

/// Provenance for a record, page, or export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SourceProvenance {
    /// Source system name.
    pub source_name: String,
    /// Source/API base URL.
    pub source_url: String,
    /// Retrieval timestamp.
    #[schemars(schema_with = "timestamp_schema")]
    pub retrieved_at: Timestamp,
    /// Access/reuse policy marker.
    pub access_policy: AccessPolicy,
    /// Tool/version string.
    pub tool: String,
}

impl SourceProvenance {
    /// Create standard Healthpoint provenance.
    pub fn healthpoint(source_url: impl Into<String>) -> Self {
        Self {
            source_name: "Healthpoint API".into(),
            source_url: source_url.into(),
            retrieved_at: Timestamp::now(),
            access_policy: AccessPolicy::default(),
            tool: format!("healthpoint-rs/{}", env!("CARGO_PKG_VERSION")),
        }
    }
}

/// RFC 3339 schema shared by provenance and export timestamps.
pub fn timestamp_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({ "type": "string", "format": "date-time" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_provenance_timestamps_keep_the_same_instant_and_wire_type() {
        for input in [
            "2026-06-30T12:34:56Z",
            "2026-06-30T12:34:56.123456789+00:00",
            "2026-07-01T00:34:56.123456789+12:00",
        ] {
            let mut value =
                serde_json::to_value(SourceProvenance::healthpoint("https://example.test"))
                    .expect("serialize synthetic provenance");
            value["retrieved_at"] = serde_json::json!(input);
            let decoded: SourceProvenance =
                serde_json::from_value(value).expect("read legacy RFC 3339 timestamp");
            assert_eq!(
                decoded.retrieved_at,
                input.parse::<Timestamp>().expect("instant")
            );
            let encoded = serde_json::to_value(&decoded).expect("serialize migrated provenance");
            assert!(encoded["retrieved_at"].is_string());
            assert_eq!(
                serde_json::from_value::<SourceProvenance>(encoded).expect("round trip"),
                decoded
            );
        }
    }

    #[test]
    fn provenance_timestamp_schema_remains_rfc3339() {
        let schema = serde_json::to_value(schemars::schema_for!(SourceProvenance))
            .expect("serialize schema");
        assert_eq!(schema["properties"]["retrieved_at"]["type"], "string");
        assert_eq!(schema["properties"]["retrieved_at"]["format"], "date-time");
    }
}
