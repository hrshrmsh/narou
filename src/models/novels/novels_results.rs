use serde::{Deserialize, Serialize, ser::SerializeSeq};

use crate::{
    models::NovelsItem,
    utils::{all_count::AllCount, de::AllCountVisitor},
};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NovelsResults {
    pub all_count: u64,
    pub search_results: Vec<NovelsItem>,
}

impl From<(u64, Vec<NovelsItem>)> for NovelsResults {
    fn from(value: (u64, Vec<NovelsItem>)) -> Self {
        Self {
            all_count: value.0,
            search_results: value.1,
        }
    }
}

// Matches Narou API
impl Serialize for NovelsResults {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut s = serializer.serialize_seq(Some((self.all_count + 1) as usize))?;

        s.serialize_element(&AllCount {
            all_count: self.all_count,
        })?;
        for r in &self.search_results {
            s.serialize_element(r)?;
        }

        s.end()
    }
}

impl<'de> Deserialize<'de> for NovelsResults {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_seq(AllCountVisitor::<NovelsResults, NovelsItem>::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::from_str;

    #[test]
    fn deserialize_sample_case() {
        let json = r#"[
            {"allcount": 1},
            {
                "title": "\u84bc\u7114\u306e\u9b54\u5973\u3000\uff5e\u3000\u5e7c\u5973\u5f37\u3044\u3000\u3010\u611f\u8b1d\uff01\u30007000\u4e07PV\u30fb\u66f8\u7c4d\u7248\u7b2c1\u5dfb2\u5dfb2026\u5e741\u670810\u65e5\u540c\u6642\u767a\u58f2\u30fb\u30b3\u30df\u30ab\u30e9\u30a4\u30ba\u4f01\u753b\u9032\u884c\u4e2d\uff01\u3011",
                "ncode": "N6868JY",
                "userid": 524732,
                "writer": "\u4e00\u3000\u4e8c\u4e09"
            }
        ]"#;

        let results: NovelsResults = from_str(json).unwrap();

        assert_eq!(results.all_count, 1);
        assert_eq!(results.search_results.len(), 1);

        let result = &results.search_results[0];

        assert_eq!(
            result.title.as_deref(),
            Some(
                "蒼焔の魔女　～　幼女強い　【感謝！　7000万PV・書籍版第1巻2巻2026年1月10日同時発売・コミカライズ企画進行中！】"
            )
        );
        assert_eq!(result.ncode.as_deref(), Some("N6868JY"));
        assert_eq!(result.userid, Some(524732));
        assert_eq!(result.writer.as_deref(), Some("一　二三"));

        // any fields not in the json are None, as expected
    }

    #[test]
    fn deserialize_zero_results() {
        let json = r#"[{"allcount": 0}]"#;

        let results: NovelsResults = from_str(json).unwrap();

        assert_eq!(results.all_count, 0);
        assert!(results.search_results.is_empty());
    }

    #[test]
    fn deserialize_multiple_results() {
        let json = r#"[
            {"allcount": 2},
            {"title": "First Novel", "ncode": "N1234AA", "userid": 111},
            {"title": "Second Novel", "ncode": "N5678BB", "writer": "Some Author"}
        ]"#;

        let results: NovelsResults = from_str(json).unwrap();

        assert_eq!(results.all_count, 2);
        assert_eq!(results.search_results.len(), 2);

        assert_eq!(
            results.search_results[0].title.as_deref(),
            Some("First Novel")
        );
        assert_eq!(results.search_results[0].userid, Some(111));
        assert_eq!(
            results.search_results[1].writer.as_deref(),
            Some("Some Author")
        );
    }

    #[test]
    fn deserialize_extra_fields_in_count() {
        let json = r#"[
            {"allcount": 1, "extra_junk": "ignored"},
            {"title": "Test Novel", "ncode": "NTEST"}
        ]"#;

        let results: NovelsResults = from_str(json).unwrap();

        assert_eq!(results.all_count, 1);
        assert_eq!(results.search_results.len(), 1);
        assert_eq!(
            results.search_results[0].title.as_deref(),
            Some("Test Novel")
        );
    }

    #[test]
    fn deserialize_mismatched_count() {
        let json = r#"[
            {"allcount": 5},
            {"title": "Only One"}
        ]"#;

        let results: NovelsResults = from_str(json).unwrap();

        assert_eq!(results.all_count, 5); // api says 5, but only 1 came—your impl accepts it
        assert_eq!(results.search_results.len(), 1);
    }

    #[test]
    #[should_panic(expected = "allcount")] // or check err msg
    fn missing_allcount_field() {
        let json = r#"[{"wrong": 1}]"#;

        from_str::<NovelsResults>(json).unwrap();
    }

    #[test]
    #[should_panic(expected = "invalid type")]
    fn invalid_allcount_type() {
        let json = r#"[{"allcount": "oops"}]"#;

        from_str::<NovelsResults>(json).unwrap();
    }
}
