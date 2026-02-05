use chrono::DateTime;
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

use crate::{
    enums::{End, NocGenre, NovelType},
    utils::serde::{bool_num, jst_datetime},
};

#[derive(Clone, Debug, Default, Hash, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NovelsR18Item {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ncode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub writer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub story: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nocgenre: Option<NocGenre>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gensaku: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword: Option<String>,
    #[serde(with = "jst_datetime", skip_serializing_if = "Option::is_none")]
    pub general_firstup: Option<DateTime<Tz>>,
    #[serde(with = "jst_datetime", skip_serializing_if = "Option::is_none")]
    pub general_lastup: Option<DateTime<Tz>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub novel_type: Option<NovelType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<End>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub general_all_no: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<u64>,
    #[serde(with = "bool_num", skip_serializing_if = "Option::is_none")]
    pub isstop: Option<bool>,
    #[serde(with = "bool_num", skip_serializing_if = "Option::is_none")]
    pub isbl: Option<bool>,
    #[serde(with = "bool_num", skip_serializing_if = "Option::is_none")]
    pub isgl: Option<bool>,
    #[serde(with = "bool_num", skip_serializing_if = "Option::is_none")]
    pub iszankoku: Option<bool>,
    #[serde(with = "bool_num", skip_serializing_if = "Option::is_none")]
    pub istensei: Option<bool>,
    #[serde(with = "bool_num", skip_serializing_if = "Option::is_none")]
    pub istenni: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_point: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daily_point: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weekly_point: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monthly_point: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quarter_point: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yearly_point: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fav_novel_cnt: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impression_cnt: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_cnt: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all_point: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all_hyoka_cnt: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sasie_cnt: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kaiwaritu: Option<u64>,
    #[serde(with = "jst_datetime", skip_serializing_if = "Option::is_none")]
    pub novelupdated_at: Option<DateTime<Tz>>,
    #[serde(with = "jst_datetime", skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<Tz>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
    use chrono_tz::Asia::Tokyo;
    use serde_json::{Value, from_str, to_string};

    #[test]
    fn test_empty_roundtrip() {
        let original = NovelsR18Item::default();
        let json = to_string(&original).unwrap();
        let deserialized: NovelsR18Item = from_str(&json).unwrap();
        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_datetime_serialization() {
        let naive = NaiveDateTime::new(
            NaiveDate::from_ymd_opt(2023, 5, 15).unwrap(),
            NaiveTime::from_hms_opt(10, 30, 45).unwrap(),
        );
        let dt = Tokyo.from_local_datetime(&naive).earliest().unwrap();

        let original = NovelsR18Item {
            general_firstup: Some(dt),
            ..Default::default()
        };

        let json = to_string(&original).unwrap();
        let value: Value = from_str(&json).unwrap();
        assert_eq!(
            value["general_firstup"].as_str().unwrap(),
            "2023-05-15 10:30:45"
        );

        let deserialized: NovelsR18Item = from_str(&json).unwrap();
        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_bool_serialization() {
        let original = NovelsR18Item {
            isstop: Some(false),
            isbl: Some(true),
            isgl: Some(false),
            iszankoku: None,
            istensei: Some(true),
            istenni: Some(false),
            ..Default::default()
        };

        let json = to_string(&original).unwrap();
        let value: Value = from_str(&json).unwrap();

        assert_eq!(value["isstop"].as_u64().unwrap(), 0);
        assert_eq!(value["isbl"].as_u64().unwrap(), 1);
        assert_eq!(value["isgl"].as_u64().unwrap(), 0);
        assert!(value["iszankoku"].is_null());
        assert_eq!(value["istensei"].as_u64().unwrap(), 1);
        assert_eq!(value["istenni"].as_u64().unwrap(), 0);

        let deserialized: NovelsR18Item = from_str(&json).unwrap();
        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_nocgenre_serialization_and_deserialization() {
        let cases = vec![
            (NocGenre::Nocturne, 1u64),
            (NocGenre::Moonlight, 2u64),
            (NocGenre::MoonlightBL, 3u64),
            (NocGenre::Midnight, 4u64),
        ];

        for (genre, expected_num) in cases {
            let original = NovelsR18Item {
                nocgenre: Some(genre),
                ..Default::default()
            };

            let json = to_string(&original).unwrap();
            let value: Value = from_str(&json).unwrap();
            assert_eq!(value["nocgenre"].as_u64().unwrap(), expected_num);

            let deserialized: NovelsR18Item = from_str(&json).unwrap();
            assert_eq!(deserialized.nocgenre, Some(genre));
            assert_eq!(original, deserialized);
        }
    }

    #[test]
    fn test_nocgenre_deserialize_from_string() {
        let json = r#"{"nocgenre":"3"}"#;
        let res: NovelsR18Item = from_str(json).unwrap();
        assert_eq!(res.nocgenre, Some(NocGenre::MoonlightBL));

        let json_num = r#"{"nocgenre":2}"#;
        let res_num: NovelsR18Item = from_str(json_num).unwrap();
        assert_eq!(res_num.nocgenre, Some(NocGenre::Moonlight));
    }

    #[test]
    fn test_full_roundtrip() {
        let naive_first = NaiveDateTime::new(
            NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            NaiveTime::from_hms_opt(0, 0, 0).unwrap(),
        );
        let firstup = Tokyo.from_local_datetime(&naive_first).earliest().unwrap();

        let naive_last = NaiveDateTime::new(
            NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(),
            NaiveTime::from_hms_opt(23, 59, 59).unwrap(),
        );
        let lastup = Tokyo.from_local_datetime(&naive_last).earliest().unwrap();

        let naive_updated = NaiveDateTime::new(
            NaiveDate::from_ymd_opt(2025, 1, 15).unwrap(),
            NaiveTime::from_hms_opt(14, 20, 0).unwrap(),
        );
        let updated = Tokyo
            .from_local_datetime(&naive_updated)
            .earliest()
            .unwrap();

        let original = NovelsR18Item {
            title: Some("テスト小説".to_string()),
            ncode: Some("n5678xy".to_string()),
            writer: Some("テスト作家".to_string()),
            story: Some("テスト用のストーリーです。".to_string()),
            nocgenre: Some(NocGenre::Nocturne),
            gensaku: None,
            keyword: Some("テスト, ファンタジー, ロマンス".to_string()),
            general_firstup: Some(firstup),
            general_lastup: Some(lastup),
            novel_type: Some(NovelType::Rensai),
            end: Some(End::Rensai),
            general_all_no: Some(85),
            length: Some(180000),
            time: Some(720),
            isstop: Some(false),
            isbl: Some(true),
            isgl: Some(false),
            iszankoku: Some(true),
            istensei: Some(true),
            istenni: Some(false),
            global_point: Some(42000),
            daily_point: Some(900),
            weekly_point: Some(6000),
            monthly_point: Some(22000),
            quarter_point: Some(70000),
            yearly_point: Some(150000),
            fav_novel_cnt: Some(3100),
            impression_cnt: Some(12000),
            review_cnt: Some(250),
            all_point: Some(48000),
            all_hyoka_cnt: Some(4000),
            sasie_cnt: Some(32),
            kaiwaritu: Some(78),
            novelupdated_at: Some(updated),
            updated_at: Some(updated),
        };

        let json = to_string(&original).unwrap();
        let deserialized: NovelsR18Item = from_str(&json).unwrap();

        assert_eq!(original, deserialized);
    }
}
