//! TODO: unit test all of these modules

pub mod bool_num {
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

    pub fn serialize<S>(v: &Option<bool>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match v {
            Some(b) => Some(if *b == true { 1u64 } else { 0u64 }).serialize(serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<u64>::deserialize(deserializer).and_then(|v| match v {
            Some(int) => match int {
                1 => Ok(Some(true)),
                0 => Ok(Some(false)),
                _ => Err(de::Error::invalid_value(
                    de::Unexpected::Unsigned(int),
                    &"an unsigned integer that is 0 or 1",
                )),
            },
            None => Ok(None),
        })
    }

    #[cfg(test)]
    mod tests {
        use serde::Serialize;
        use serde_test::{Token, assert_tokens};

        use super::*;

        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        struct MockRequest {
            #[serde(with = "super")]
            v: Option<bool>,
        }

        #[test]
        fn bool_num_none() {
            let req = MockRequest { v: None };

            assert_tokens(
                &req,
                &[
                    Token::Struct {
                        name: "MockRequest",
                        len: 1,
                    },
                    Token::Str("v"),
                    Token::None,
                    Token::StructEnd,
                ],
            );
        }

        #[test]
        fn bool_num_true() {
            let req = MockRequest { v: Some(true) };

            assert_tokens(
                &req,
                &[
                    Token::Struct {
                        name: "MockRequest",
                        len: 1,
                    },
                    Token::Str("v"),
                    Token::Some,
                    Token::U64(1),
                    Token::StructEnd,
                ],
            );
        }

        #[test]
        fn bool_num_false() {
            let req = MockRequest { v: Some(false) };

            assert_tokens(
                &req,
                &[
                    Token::Struct {
                        name: "MockRequest",
                        len: 1,
                    },
                    Token::Str("v"),
                    Token::Some,
                    Token::U64(0),
                    Token::StructEnd,
                ],
            );
        }
    }
}

pub mod stop {
    use serde::{Deserialize, Deserializer, Serializer, de};

    pub fn serialize<S>(v: &Option<bool>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match v {
            Some(b) => serializer.serialize_u64(if *b == true { 2 } else { 1 }),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<u64>::deserialize(deserializer).and_then(|v| match v {
            Some(int) => match int {
                2 => Ok(Some(true)),
                1 => Ok(Some(false)),
                _ => Err(de::Error::invalid_value(
                    de::Unexpected::Unsigned(int),
                    &"an unsigned integer that is 1 or 2",
                )),
            },
            None => Ok(None),
        })
    }
}

pub mod jst_datetime {
    use chrono::{DateTime, NaiveDateTime, TimeZone};
    use chrono_tz::{Asia::Tokyo, Tz};
    use serde::{Deserialize, Deserializer, Serializer, de};

    const FORMAT: &str = "%Y-%m-%d %H:%M:%S";

    pub fn serialize<S>(dt: &Option<DateTime<Tz>>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match dt {
            Some(datetime) => serializer.serialize_str(&datetime.format(FORMAT).to_string()),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<DateTime<Tz>>, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<String>::deserialize(deserializer)?
            .map(|s| {
                Tokyo
                    .from_local_datetime(
                        &NaiveDateTime::parse_from_str(&s, FORMAT).map_err(de::Error::custom)?,
                    )
                    .earliest()
                    .ok_or_else(|| de::Error::custom("invalid/ambiguous local time in Asia/Tokyo"))
            })
            .transpose()
    }
}

pub mod dashed_list {
    use serde::{Deserialize, Deserializer, Serializer, de, ser};
    use std::{
        fmt::{self, Display, Write},
        iter,
        str::FromStr,
    };

    // extracted for testing
    pub fn to_dashed_list_str<'a, I>(list: &'a I) -> Result<String, fmt::Error>
    where
        &'a I: IntoIterator,
        <&'a I as IntoIterator>::Item: Display,
    {
        let mut s = String::new();
        for (i, v) in list.into_iter().enumerate() {
            if i > 0 {
                s.push_str("-");
            }
            // should never err
            write!(&mut s, "{v}")?;
        }
        Ok(s)
    }

    pub fn serialize<'a, S, I>(list: &'a I, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
        &'a I: IntoIterator,
        <&'a I as IntoIterator>::Item: Display,
    {
        serializer.serialize_str(
            &to_dashed_list_str(list).map_err(|_| ser::Error::custom("write! macro to work"))?,
        )
    }

    pub fn deserialize<'de, D, T, C>(deserializer: D) -> Result<C, D::Error>
    where
        D: Deserializer<'de>,
        T: FromStr,
        <T as FromStr>::Err: Display,
        C: FromIterator<T>,
    {
        let s = String::deserialize(deserializer)?;

        if s.is_empty() {
            return Ok(C::from_iter(iter::empty()));
        }

        if s.starts_with('-') || s.ends_with('-') || s.contains("--") {
            return Err(de::Error::custom("invalid dashed list"));
        }

        s.split('-')
            .map(|t| {
                T::from_str(t).map_err(|e| {
                    de::Error::custom(format!("failed to parse item {t}: {}", e.to_string()))
                })
            })
            .collect()
    }

    pub fn deserialize_str<'de, D, C>(deserializer: D) -> Result<C, D::Error>
    where
        D: Deserializer<'de>,
        C: FromIterator<&'de str>,
    {
        let s = <&str>::deserialize(deserializer)?;

        if s.is_empty() {
            return Ok(C::from_iter(iter::empty()));
        }

        if s.starts_with('-') || s.ends_with('-') || s.contains("--") {
            return Err(de::Error::custom("invalid dashed list"));
        }

        Ok(s.split('-').collect())
    }
}

pub mod spaced_list {
    use serde::{Deserialize, Deserializer, Serializer, ser};
    use std::fmt::{Display, Write};

    pub fn serialize<'a, S, I>(list: &'a I, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
        &'a I: IntoIterator,
        <&'a I as IntoIterator>::Item: Display,
    {
        let mut s = String::new();
        for (i, v) in list.into_iter().enumerate() {
            if i > 0 {
                // always serializes with half-width whitespaces
                s.push_str(" ");
            }
            // should never err
            write!(&mut s, "{v}").map_err(|_| ser::Error::custom("write! macro to work"))?;
        }
        serializer.serialize_str(&s)
    }

    pub fn deserialize<'de, D, C>(deserializer: D) -> Result<C, D::Error>
    where
        D: Deserializer<'de>,
        C: FromIterator<&'de str>,
    {
        // this is more permissive than the API but functional enough in practice
        Ok(<&str>::deserialize(deserializer)?
            .split(|c: char| c.is_whitespace())
            .filter(|s| !s.is_empty())
            .collect())
    }
}
