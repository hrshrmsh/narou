use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{
    enums::{
        BigGenre, Buntai, DateRange, Encoding, Genre, IntRange, LibType, NovelOrder, NovelOutput,
        SeriesType, UpdateType,
    },
    models::novels::NovelsFlags,
    utils::{self, skip},
};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NovelsRequest<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gzip: Option<u64>,
    #[serde(rename = "out", skip_serializing_if = "Option::is_none")]
    pub encoding: Option<Encoding>,
    #[serde(
        rename = "of",
        skip_serializing_if = "HashSet::is_empty",
        with = "utils::serde::dashed_list"
    )]
    pub output_format: HashSet<NovelOutput>,
    #[serde(rename = "lim", skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    #[serde(rename = "st", skip_serializing_if = "Option::is_none")]
    pub start: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<NovelOrder>,
    #[serde(skip_serializing_if = "skip::libtype")]
    pub libtype: Option<LibType>,
    #[serde(rename = "updatetype", skip_serializing_if = "skip::update_type")]
    pub update_type: Option<UpdateType>,
    #[serde(
        rename = "word",
        skip_serializing_if = "HashSet::is_empty",
        borrow,
        with = "utils::serde::spaced_list"
    )]
    pub words: HashSet<&'a str>,
    #[serde(
        rename = "notword",
        skip_serializing_if = "HashSet::is_empty",
        with = "utils::serde::spaced_list"
    )]
    pub not_words: HashSet<&'a str>,
    #[serde(
        rename = "title",
        skip_serializing_if = "skip::boolnum",
        with = "utils::serde::bool_num"
    )]
    pub search_title: Option<bool>,
    #[serde(
        rename = "ex",
        skip_serializing_if = "skip::boolnum",
        with = "utils::serde::bool_num"
    )]
    pub search_synopsis: Option<bool>,
    #[serde(
        rename = "keyword",
        skip_serializing_if = "skip::boolnum",
        with = "utils::serde::bool_num"
    )]
    pub search_keyword: Option<bool>,
    #[serde(
        rename = "wname",
        skip_serializing_if = "skip::boolnum",
        with = "utils::serde::bool_num"
    )]
    pub search_author: Option<bool>,
    #[serde(
        rename = "biggenre",
        skip_serializing_if = "HashSet::is_empty",
        with = "utils::serde::dashed_list"
    )]
    pub biggenres: HashSet<BigGenre>,
    #[serde(
        rename = "notbiggenre",
        skip_serializing_if = "HashSet::is_empty",
        with = "utils::serde::dashed_list"
    )]
    pub notbiggenres: HashSet<BigGenre>,
    #[serde(
        rename = "genre",
        skip_serializing_if = "HashSet::is_empty",
        with = "utils::serde::dashed_list"
    )]
    pub genres: HashSet<Genre>,
    #[serde(
        rename = "notgenre",
        skip_serializing_if = "HashSet::is_empty",
        with = "utils::serde::dashed_list"
    )]
    pub notgenres: HashSet<Genre>,
    #[serde(
        rename = "userid",
        skip_serializing_if = "HashSet::is_empty",
        with = "utils::serde::dashed_list"
    )]
    pub user_ids: HashSet<u64>,
    #[serde(flatten)]
    pub flags: NovelsFlags,
    #[serde(skip_serializing_if = "skip::int_range")]
    pub length: Option<IntRange>,
    #[serde(skip_serializing_if = "skip::int_range")]
    pub kaiwaritu: Option<IntRange>,
    #[serde(skip_serializing_if = "skip::int_range")]
    pub sasie: Option<IntRange>,
    #[serde(skip_serializing_if = "skip::int_range")]
    pub time: Option<IntRange>,
    #[serde(
        rename = "ncode",
        skip_serializing_if = "HashSet::is_empty",
        serialize_with = "utils::serde::dashed_list::serialize",
        deserialize_with = "utils::serde::dashed_list::deserialize_str"
    )]
    pub ncodes: HashSet<&'a str>,
    #[serde(rename = "type")]
    pub series_type: Option<SeriesType>,
    #[serde(
        skip_serializing_if = "HashSet::is_empty",
        with = "utils::serde::dashed_list"
    )]
    pub buntai: HashSet<Buntai>,
    #[serde(with = "utils::serde::stop", skip_serializing_if = "Option::is_none")]
    pub stop: Option<bool>,
    #[serde(skip_serializing_if = "skip::date_range")]
    pub lastup: Option<DateRange>,
    #[serde(skip_serializing_if = "skip::date_range")]
    pub lastupdate: Option<DateRange>,
    #[serde(with = "utils::serde::bool_num", skip_serializing_if = "skip::boolnum")]
    pub ispickup: Option<bool>,
}

#[cfg(test)]
mod tests {

    use super::*;
    use chrono::{TimeZone, Utc};
    use chrono_tz::Asia::Tokyo;
    use serde_urlencoded;

    #[test]
    fn test_search_request_encoding() {
        let req = NovelsRequest {
            gzip: Some(5),
            encoding: Some(Encoding::JSON),
            limit: Some(5),
            words: HashSet::from(["異世界"]),
            lastup: Some(DateRange::Range {
                start: None,
                end: Some(
                    Utc.timestamp_opt(1262271600, 0)
                        .single()
                        .unwrap()
                        .with_timezone(&Tokyo),
                ),
            }),
            flags: NovelsFlags {
                r15: Some(false.into()),
                ..Default::default()
            },
            ..Default::default()
        };

        let encoded = serde_urlencoded::to_string(&req).unwrap();

        let expected =
            "gzip=5&out=json&lim=5&word=%E7%95%B0%E4%B8%96%E7%95%8C&notr15=1&lastup=-1262271600";
        assert_eq!(encoded, expected);
    }
}
