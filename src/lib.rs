pub mod enums;
pub mod error;
pub mod models;
pub mod utils;

use chrono::{DateTime, TimeZone};
use models::{
    NovelsBuilder, NovelsR18Builder, RType, RankingHistoryBuilder, RankingsBuilder, UsersBuilder,
};

use crate::{error::NarouError, models::RankingType};

pub const SEARCH_API_URL: &str = "https://api.syosetu.com/novelapi/api/";
pub const SEARCH_R18_API_URL: &str = "https://api.syosetu.com/novel18api/api/";
pub const RANKING_HISTORY_API_URL: &str = "https://api.syosetu.com/rank/rankget/";
pub const RANKING_API_URL: &str = "https://api.syosetu.com/rank/rankin/";
pub const USER_API_URL: &str = "https://api.syosetu.com/userapi/api/";

pub fn novels<'a>() -> NovelsBuilder<'a> {
    NovelsBuilder::new()
}

pub fn novels_r18<'a>() -> NovelsR18Builder<'a> {
    NovelsR18Builder::new()
}

pub fn ranking_history<T: TimeZone>(
    date: DateTime<T>,
    ranking_type: RankingType,
) -> Result<RankingHistoryBuilder, NarouError> {
    Ok(RankingHistoryBuilder::new(RType::new(date, ranking_type)?))
}

pub fn rankings<'a>(ncode: &'a str) -> RankingsBuilder<'a> {
    RankingsBuilder::new(ncode)
}

pub fn users<'a>() -> UsersBuilder<'a> {
    UsersBuilder::new()
}
