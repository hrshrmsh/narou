use serde::{Deserialize, Serialize, ser::SerializeSeq};

use crate::{
    models::NovelsR18Item,
    utils::{all_count::AllCount, de::AllCountVisitor},
};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NovelsR18Results {
    pub all_count: u64,
    pub search_results: Vec<NovelsR18Item>,
}

impl From<(u64, Vec<NovelsR18Item>)> for NovelsR18Results {
    fn from(value: (u64, Vec<NovelsR18Item>)) -> Self {
        Self {
            all_count: value.0,
            search_results: value.1,
        }
    }
}

// Matches Narou API
impl Serialize for NovelsR18Results {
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

impl<'de> Deserialize<'de> for NovelsR18Results {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_seq(AllCountVisitor::<NovelsR18Results, NovelsR18Item>::new())
    }
}

#[cfg(test)]
mod tests {
    use crate::enums::NocGenre;

    use super::*;
    use serde_json::from_str;

    #[test]
    fn deserialize_sample_case() {
        let json = r#"[
            {"allcount": 1},
            {
                "title": "サンプルR18小説　～テスト用タイトル～",
                "ncode": "N9999ZZ",
                "writer": "テスト作家",
                "nocgenre": 1,
                "story": "これはテスト用のストーリー概要です。"
            }
        ]"#;

        let results: NovelsR18Results = from_str(json).unwrap();

        assert_eq!(results.all_count, 1);
        assert_eq!(results.search_results.len(), 1);

        let result = &results.search_results[0];

        assert_eq!(
            result.title.as_deref(),
            Some("サンプルR18小説　～テスト用タイトル～")
        );
        assert_eq!(result.ncode.as_deref(), Some("N9999ZZ"));
        assert_eq!(result.writer.as_deref(), Some("テスト作家"));
        assert_eq!(result.nocgenre, Some(NocGenre::Nocturne));
        assert_eq!(
            result.story.as_deref(),
            Some("これはテスト用のストーリー概要です。")
        );

        // any fields not in the json are None, as expected
    }

    #[test]
    fn deserialize_zero_results() {
        let json = r#"[{"allcount": 0}]"#;

        let results: NovelsR18Results = from_str(json).unwrap();

        assert_eq!(results.all_count, 0);
        assert!(results.search_results.is_empty());
    }

    #[test]
    fn deserialize_multiple_results() {
        let json = r#"[
            {"allcount": 2},
            {"title": "First R18 Novel", "ncode": "N1111AA", "writer": "Author One", "nocgenre": 2},
            {"title": "Second R18 Novel", "ncode": "N2222BB", "story": "Another test story"}
        ]"#;

        let results: NovelsR18Results = from_str(json).unwrap();

        assert_eq!(results.all_count, 2);
        assert_eq!(results.search_results.len(), 2);

        assert_eq!(
            results.search_results[0].title.as_deref(),
            Some("First R18 Novel")
        );
        assert_eq!(
            results.search_results[0].nocgenre,
            Some(NocGenre::Moonlight)
        );
        assert_eq!(
            results.search_results[1].story.as_deref(),
            Some("Another test story")
        );
    }

    #[test]
    fn deserialize_extra_fields_in_count() {
        let json = r#"[
            {"allcount": 1, "extra_junk": "ignored"},
            {"title": "Test R18 Novel", "ncode": "NTEST", "nocgenre": 3}
        ]"#;

        let results: NovelsR18Results = from_str(json).unwrap();

        assert_eq!(results.all_count, 1);
        assert_eq!(results.search_results.len(), 1);
        assert_eq!(
            results.search_results[0].title.as_deref(),
            Some("Test R18 Novel")
        );
        assert_eq!(
            results.search_results[0].nocgenre,
            Some(NocGenre::MoonlightBL)
        );
    }

    #[test]
    fn deserialize_mismatched_count() {
        let json = r#"[
            {"allcount": 5},
            {"title": "Only One R18", "ncode": "NSINGLE", "nocgenre": 4}
        ]"#;

        let results: NovelsR18Results = from_str(json).unwrap();

        assert_eq!(results.all_count, 5); // api claims 5, but only 1 provided—impl accepts it
        assert_eq!(results.search_results.len(), 1);
        assert_eq!(results.search_results[0].nocgenre, Some(NocGenre::Midnight));
    }

    #[test]
    #[should_panic(expected = "allcount")]
    fn missing_allcount_field() {
        let json = r#"[{"wrong": 1}]"#;

        from_str::<NovelsR18Results>(json).unwrap();
    }

    #[test]
    #[should_panic(expected = "invalid type")]
    fn invalid_allcount_type() {
        let json = r#"[{"allcount": "oops"}]"#;

        from_str::<NovelsR18Results>(json).unwrap();
    }
}
