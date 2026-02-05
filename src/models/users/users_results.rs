use serde::{Deserialize, Serialize, ser::SerializeSeq};

use crate::{
    models::UsersItem,
    utils::{all_count::AllCount, de::AllCountVisitor},
};

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub struct UsersResults {
    pub all_count: u64,
    pub user_results: Vec<UsersItem>,
}

impl From<(u64, Vec<UsersItem>)> for UsersResults {
    fn from(value: (u64, Vec<UsersItem>)) -> Self {
        Self {
            all_count: value.0,
            user_results: value.1,
        }
    }
}

// Matches Narou API
impl Serialize for UsersResults {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut s = serializer.serialize_seq(Some((self.user_results.len() + 1) as usize))?;

        s.serialize_element(&AllCount {
            all_count: self.all_count,
        })?;
        for r in &self.user_results {
            s.serialize_element(r)?;
        }

        s.end()
    }
}

impl<'de> Deserialize<'de> for UsersResults {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_seq(AllCountVisitor::<UsersResults, UsersItem>::new())
    }
}
