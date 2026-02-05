use crate::enums::{BigGenre, End, Genre, NovelType};
use crate::utils::serde::{bool_num, jst_datetime};

use chrono::DateTime;
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NovelsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ncode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub userid: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub writer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub story: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biggenre: Option<BigGenre>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genre: Option<Genre>,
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
    pub isr15: Option<bool>,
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
    use serde_json::{from_str, to_string};

    #[test]
    fn test_empty_serialization() {
        let result = NovelsItem::default();
        let json = to_string(&result).unwrap();
        assert_eq!(json, "{}");
    }

    #[test]
    fn test_datetime_serialization() {
        let naive = NaiveDateTime::new(
            NaiveDate::from_ymd_opt(2023, 5, 15).unwrap(),
            NaiveTime::from_hms_opt(10, 30, 45).unwrap(),
        );
        let dt = Tokyo.from_local_datetime(&naive).earliest().unwrap();

        let result = NovelsItem {
            general_firstup: Some(dt),
            ..Default::default()
        };

        let json = to_string(&result).unwrap();
        assert_eq!(json, r#"{"general_firstup":"2023-05-15 10:30:45"}"#);
    }

    #[test]
    fn test_bool_serialization() {
        let result = NovelsItem {
            isstop: Some(false),
            isr15: Some(true),
            isbl: None, // should be skipped
            isgl: Some(false),
            ..Default::default()
        };

        let json = to_string(&result).unwrap();
        assert_eq!(json, r#"{"isstop":0,"isr15":1,"isgl":0}"#);
    }

    #[test]
    fn test_enum_serialization() {
        let result = NovelsItem {
            biggenre: Some(BigGenre::Fantasy),
            genre: Some(Genre::FantasyHigh),
            novel_type: Some(NovelType::Tanpen),
            end: Some(End::KanketsuOrTanpen),
            ..Default::default()
        };

        let json = to_string(&result).unwrap();
        assert_eq!(json, r#"{"biggenre":2,"genre":201,"novel_type":2,"end":0}"#);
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

        let original = NovelsItem {
            title: Some("異世界でチート生活始めました".to_string()),
            ncode: Some("n1234ab".to_string()),
            userid: Some(98765),
            writer: Some("なろう太郎".to_string()),
            story: Some("主人公が異世界転生して無双する話です。".to_string()),
            biggenre: Some(BigGenre::Fantasy),
            genre: Some(Genre::RenaiIsekai),
            gensaku: None, // explicitly none → skipped
            keyword: Some("異世界,転生,チート,ハーレム".to_string()),
            general_firstup: Some(firstup),
            general_lastup: Some(lastup),
            novel_type: Some(NovelType::Rensai),
            end: Some(End::Rensai),
            general_all_no: Some(120),
            length: Some(250000),
            time: Some(900),
            isstop: Some(false),
            isr15: Some(true),
            isbl: Some(true),
            isgl: Some(false),
            iszankoku: Some(true),
            istensei: Some(true),
            istenni: Some(false),
            global_point: Some(55000),
            daily_point: Some(1200),
            weekly_point: Some(8000),
            monthly_point: Some(30000),
            quarter_point: Some(90000),
            yearly_point: Some(200000),
            fav_novel_cnt: Some(4200),
            impression_cnt: Some(15000),
            review_cnt: Some(320),
            all_point: Some(60000),
            all_hyoka_cnt: Some(5000),
            sasie_cnt: Some(45),
            kaiwaritu: Some(85),
            novelupdated_at: Some(updated),
            updated_at: Some(updated),
        };

        let json = to_string(&original).unwrap();
        let deserialized: NovelsItem = from_str(&json).unwrap();

        assert_eq!(original, deserialized);
    }
}
