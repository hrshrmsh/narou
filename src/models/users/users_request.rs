use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{
    enums::{Encoding, LibType, UserOrder, UserOutput},
    utils::{self, skip},
};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UsersRequest<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gzip: Option<u64>,
    #[serde(rename = "out", skip_serializing_if = "Option::is_none")]
    pub encoding: Option<Encoding>,
    #[serde(
        rename = "of",
        skip_serializing_if = "HashSet::is_empty",
        with = "utils::serde::dashed_list"
    )]
    pub output_format: HashSet<UserOutput>,
    #[serde(rename = "lim", skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    #[serde(rename = "st", skip_serializing_if = "Option::is_none")]
    pub start: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<UserOrder>,
    #[serde(skip_serializing_if = "skip::libtype")]
    pub libtype: Option<LibType>,
    #[serde(
        rename = "word",
        skip_serializing_if = "HashSet::is_empty",
        serialize_with = "utils::serde::dashed_list::serialize",
        deserialize_with = "utils::serde::dashed_list::deserialize_str"
    )]
    pub words: HashSet<&'a str>,
    #[serde(
        rename = "notword",
        skip_serializing_if = "HashSet::is_empty",
        serialize_with = "utils::serde::dashed_list::serialize",
        deserialize_with = "utils::serde::dashed_list::deserialize_str"
    )]
    pub not_words: HashSet<&'a str>,
    #[serde(rename = "userid", skip_serializing_if = "Option::is_none")]
    pub user_id: Option<u64>,
    #[serde(rename = "name1st", skip_serializing_if = "Option::is_none")]
    pub first_character: Option<&'a str>,
    #[serde(rename = "minnovel", skip_serializing_if = "Option::is_none")]
    pub min_novels: Option<u64>,
    #[serde(rename = "maxnovel", skip_serializing_if = "Option::is_none")]
    pub max_novels: Option<u64>,
    #[serde(rename = "minreview", skip_serializing_if = "Option::is_none")]
    pub min_reviews: Option<u64>,
    #[serde(rename = "maxreview", skip_serializing_if = "Option::is_none")]
    pub max_reviews: Option<u64>,
}
