use serde::{Deserialize, Serialize};

use crate::enums::{Encoding, LibType};

#[derive(Clone, Debug, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankingsRequest<'a> {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gzip: Option<u64>,
    #[serde(rename = "out", default, skip_serializing_if = "Option::is_none")]
    pub encoding: Option<Encoding>,
    pub ncode: &'a str,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub libtype: Option<LibType>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_urlencoded;

    #[test]
    fn test_ranking_request_serde_urlencoded() {
        let ncode = "n0317lo";
        let original = RankingsRequest {
            gzip: Some(5),
            encoding: Some(Encoding::YAML),
            ncode,
            libtype: Some(LibType::New),
        };

        let serialized = serde_urlencoded::to_string(&original).expect("failed to serialize");

        assert_eq!(serialized, "gzip=5&out=yaml&ncode=n0317lo&libtype=2");

        let roundtripped: RankingsRequest<'_> =
            serde_urlencoded::from_str(&serialized).expect("roundtrip deserialization failed");

        assert_eq!(roundtripped.gzip, original.gzip);
        assert_eq!(roundtripped.encoding, original.encoding);
        assert_eq!(roundtripped.ncode, original.ncode);
        assert_eq!(roundtripped.libtype, original.libtype);

        let api_query = "out=yaml&ncode=n0317lo&gzip=5&libtype=2";
        let from_api: RankingsRequest<'_> =
            serde_urlencoded::from_str(api_query).expect("deserialization from api query failed");

        assert_eq!(from_api.gzip, Some(5));
        assert_eq!(from_api.encoding, Some(Encoding::YAML));
        assert_eq!(from_api.ncode, "n0317lo");
        assert_eq!(from_api.libtype, Some(LibType::New));

        let serialized_again =
            serde_urlencoded::to_string(&from_api).expect("reserialization failed");
        assert_eq!(serialized_again, serialized);
    }
}
