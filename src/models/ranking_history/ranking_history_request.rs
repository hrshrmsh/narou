use serde::{Deserialize, Serialize};

use crate::{
    enums::{Encoding, LibType},
    models::RType,
    utils::skip,
};

#[derive(Clone, Debug, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankingHistoryRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gzip: Option<u64>,
    #[serde(rename = "out", default, skip_serializing_if = "Option::is_none")]
    pub encoding: Option<Encoding>,
    pub rtype: RType,
    #[serde(default, skip_serializing_if = "skip::libtype")]
    pub libtype: Option<LibType>,
}
