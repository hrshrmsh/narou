use std::borrow::Cow;

use serde::{Deserialize, Serialize, de, ser::SerializeMap};

#[derive(Clone, Debug, Default, Hash, Eq, PartialEq)]
// #[serde(default)]
pub struct UsersItem {
    // #[serde(rename = "userid", default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<u64>,
    // #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    // #[serde(skip_serializing_if = "Option::is_none")]
    pub yomikata: Option<String>,
    // #[serde(rename = "name1st", skip_serializing_if = "Option::is_none")]
    pub first_character: Option<String>,
    // #[serde(rename = "novel_cnt", skip_serializing_if = "Option::is_none")]
    pub novel_count: Option<u64>,
    // #[serde(rename = "review_cnt", skip_serializing_if = "Option::is_none")]
    pub review_count: Option<u64>,
    // #[serde(rename = "novel_length", skip_serializing_if = "Option::is_none")]
    pub novel_length: Option<u64>,
    // #[serde(rename = "sum_global_point", skip_serializing_if = "Option::is_none")]
    pub global_points: Option<u64>,
}

impl UsersItem {
    fn some_cnt(&self) -> usize {
        let mut cnt = 0;

        if self.user_id.is_some() {
            cnt += 1;
        }
        if self.name.is_some() {
            cnt += 1;
        }
        if self.yomikata.is_some() {
            cnt += 1;
        }
        if self.first_character.is_some() {
            cnt += 1;
        }
        if self.novel_count.is_some() {
            cnt += 1;
        }
        if self.review_count.is_some() {
            cnt += 1;
        }
        if self.novel_length.is_some() {
            cnt += 1;
        }
        if self.global_points.is_some() {
            cnt += 1;
        }

        cnt
    }
}

// written to support pedantic serde impls
impl Serialize for UsersItem {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut map = serializer.serialize_map(Some(self.some_cnt()))?;
        if let Some(user_id) = &self.user_id {
            map.serialize_entry("userid", user_id)?;
        }
        if let Some(name) = &self.name {
            map.serialize_entry("name", name)?;
        }
        if let Some(yomikata) = &self.yomikata {
            map.serialize_entry("yomikata", yomikata)?;
        }
        if let Some(first_character) = &self.first_character {
            map.serialize_entry("name1st", first_character)?;
        }
        if let Some(novel_count) = &self.novel_count {
            map.serialize_entry("novel_cnt", novel_count)?;
        }
        if let Some(review_count) = &self.review_count {
            map.serialize_entry("review_cnt", review_count)?;
        }
        if let Some(novel_length) = &self.novel_length {
            map.serialize_entry("novel_length", novel_length)?;
        }
        if let Some(global_points) = &self.global_points {
            map.serialize_entry("sum_global_point", global_points)?;
        }
        map.end()
    }
}

struct UsersVisitor;

impl<'de> de::Visitor<'de> for UsersVisitor {
    type Value = UsersItem;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(formatter, "a map or struct of a users item")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: de::MapAccess<'de>,
    {
        let mut user_id: Option<u64> = None;
        let mut name: Option<String> = None;
        let mut yomikata: Option<String> = None;
        let mut first_character: Option<String> = None;
        let mut novel_count: Option<u64> = None;
        let mut review_count: Option<u64> = None;
        let mut novel_length: Option<u64> = None;
        let mut global_points: Option<u64> = None;

        while let Some(key) = map.next_key::<Cow<'de, str>>()? {
            match key.as_ref() {
                "userid" => {
                    user_id = Some(map.next_value()?);
                }
                "name" => {
                    name = Some(map.next_value()?);
                }
                "yomikata" => {
                    yomikata = Some(map.next_value()?);
                }
                "name1st" => {
                    first_character = Some(map.next_value()?);
                }
                "novel_cnt" => {
                    novel_count = Some(map.next_value()?);
                }
                "review_cnt" => {
                    review_count = Some(map.next_value()?);
                }
                "novel_length" => {
                    novel_length = Some(map.next_value()?);
                }
                "sum_global_point" => {
                    global_points = Some(map.next_value()?);
                }
                _ => {
                    let _ = map.next_value::<de::IgnoredAny>()?;
                }
            }
        }

        Ok(UsersItem {
            user_id,
            name,
            yomikata,
            first_character,
            novel_count,
            review_count,
            novel_length,
            global_points,
        })
    }
}

impl<'de> Deserialize<'de> for UsersItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(UsersVisitor)
    }
}
