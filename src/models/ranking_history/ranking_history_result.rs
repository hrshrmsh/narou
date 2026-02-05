use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Hash, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RankingHistoryResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    ncode: Option<String>,
    #[serde(rename = "pt", skip_serializing_if = "Option::is_none")]
    points: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rank: Option<u64>,
}
