use serde::{Deserialize, Serialize};

use crate::models::RType;

#[derive(Clone, Debug, Default, Hash, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RankingsResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    rtype: Option<RType>,
    #[serde(rename = "pt", skip_serializing_if = "Option::is_none")]
    points: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rank: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::RankingsResult;
    use serde_json::{Value, from_str, to_string, to_value};

    const SAMPLE_JSON: &str = r#"{
        "pt": 258,
        "rank": 149,
        "rtype": "20251228-d"
    }"#;

    #[test]
    fn round_trip_content_matches_sample() {
        let expected: Value = from_str(SAMPLE_JSON).unwrap();

        let rr: RankingsResult = from_str(SAMPLE_JSON).unwrap();

        let serialized: Value = to_value(&rr).unwrap();

        assert_eq!(serialized, expected);
    }

    #[test]
    fn round_trip_preserves_equality() {
        let rr: RankingsResult = from_str(SAMPLE_JSON).unwrap();

        let json = to_string(&rr).unwrap();

        let rr2: RankingsResult = from_str(&json).unwrap();

        assert_eq!(rr, rr2);
    }

    #[test]
    fn serialize_default_is_empty_object() {
        let rr = RankingsResult::default();

        let json = to_string(&rr).unwrap();

        assert_eq!(json, "{}");
    }

    #[test]
    fn partial_deserialize_skips_missing_on_serialize() {
        let partial = r#"{"pt": 258}"#;

        let rr: RankingsResult = from_str(partial).unwrap();

        assert_eq!(rr.points, Some(258));
        assert_eq!(rr.rank, None);
        assert_eq!(rr.rtype, None);

        let json = to_string(&rr).unwrap();
        assert_eq!(json, r#"{"pt":258}"#);
    }

    #[test]
    fn empty_input_deserializes_to_default() {
        let rr: RankingsResult = from_str("{}").unwrap();

        assert_eq!(rr, RankingsResult::default());
    }
}
