mod flags;
mod novels;
mod novels_r18;
mod ranking_history;
mod rankings;
mod rtype;
mod users;

pub use novels::NovelsBuilder;
pub use novels::NovelsItem;
pub use novels::NovelsResults;

pub use novels_r18::NovelsR18Builder;
pub use novels_r18::NovelsR18Item;
pub use novels_r18::NovelsR18Results;

pub use rankings::RankingsBuilder;
pub use rankings::RankingsResult;

pub use ranking_history::RankingHistoryBuilder;
pub use ranking_history::RankingHistoryResult;

pub use users::UsersBuilder;
pub use users::UsersItem;
pub use users::UsersRequest;
pub use users::UsersResults;

pub use rtype::RType;
pub use rtype::RankingType;
