use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{
    enums::{
        Buntai, DateRange, Encoding, IntRange, LibType, NocGenre, NovelOrder, R18Output,
        SeriesType, UpdateType,
    },
    models::novels_r18::NovelsR18Flags,
    utils::{self, skip},
};

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NovelsR18Request<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gzip: Option<u64>,
    #[serde(rename = "out", skip_serializing_if = "Option::is_none")]
    pub encoding: Option<Encoding>,
    #[serde(
        rename = "of",
        skip_serializing_if = "HashSet::is_empty",
        with = "utils::serde::dashed_list"
    )]
    pub output_format: HashSet<R18Output>,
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
        borrow, // this code will not compile w/o this borrow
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
        rename = "nocgenre",
        skip_serializing_if = "HashSet::is_empty",
        with = "utils::serde::dashed_list"
    )]
    pub nocgenres: HashSet<NocGenre>,
    #[serde(
        rename = "notnocgenre",
        skip_serializing_if = "HashSet::is_empty",
        with = "utils::serde::dashed_list"
    )]
    pub notnocgenres: HashSet<NocGenre>,
    #[serde(
        rename = "xid",
        skip_serializing_if = "HashSet::is_empty",
        with = "utils::serde::dashed_list"
    )]
    pub x_ids: HashSet<u64>,
    #[serde(flatten)]
    pub flags: NovelsR18Flags,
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
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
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
    #[serde(skip_serializing_if = "skip::boolnum", with = "utils::serde::bool_num")]
    pub ispickup: Option<bool>,
}
