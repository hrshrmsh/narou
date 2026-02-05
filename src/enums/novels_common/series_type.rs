use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

use crate::{error::NarouError, utils::de::StrVisitor};

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum SeriesType {
    Short,
    RensaiNow,
    RensaiEnd,
    Rensai,
    ShortAndRensai,
}

impl fmt::Display for SeriesType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Short => "t",
            Self::RensaiNow => "r",
            Self::RensaiEnd => "er",
            Self::Rensai => "re",
            Self::ShortAndRensai => "ter",
        };

        write!(f, "{s}")
    }
}

impl FromStr for SeriesType {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "t" => Ok(Self::Short),
            "r" => Ok(Self::RensaiNow),
            "er" => Ok(Self::RensaiEnd),
            "re" => Ok(Self::Rensai),
            "ter" => Ok(Self::ShortAndRensai),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "series_type",
                value: s.to_string(),
            }),
        }
    }
}

impl Serialize for SeriesType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for SeriesType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_str(StrVisitor::<Self>::new("series_type"))
    }
}

#[cfg(test)]
mod tests {
    use serde_test::{Token, assert_de_tokens_error, assert_tokens};

    use super::*;

    const VARIANTS: &[(SeriesType, &str)] = &[
        (SeriesType::Short, "t"),
        (SeriesType::RensaiNow, "r"),
        (SeriesType::RensaiEnd, "er"),
        (SeriesType::Rensai, "re"),
        (SeriesType::ShortAndRensai, "ter"),
    ];

    #[test]
    fn series_type_ser_de() {
        for &(variant, expected) in VARIANTS {
            assert_tokens(&variant, &[Token::Str(&expected)]);
        }
    }

    #[test]
    fn series_type_de_invalid() {
        let invalid_strs = ["xx", "z", "123", "foo", "ret", "rr", "ER", "TER?"];

        for &invalid in &invalid_strs {
            let expected_msg = format!("invalid series_type value: {}", invalid);
            assert_de_tokens_error::<SeriesType>(&[Token::Str(invalid)], &expected_msg);
        }
    }
}
