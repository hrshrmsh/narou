use serde::{Deserialize, Deserializer, Serialize};
use std::{fmt, str::FromStr};

use crate::{
    error::NarouError,
    utils::{de::IntEnumVisitor, macros},
};

/// Major Genre
#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq, Serialize)]
#[serde(into = "u64")]
pub enum BigGenre {
    /// Unselected
    Unselected,
    /// Romance
    Renai,
    /// Fantasy
    Fantasy,
    /// Literature
    Bungei,
    /// SF
    Sf,
    /// Other
    Sonota,
    /// No genre
    NonGenre,
}

impl From<BigGenre> for u64 {
    fn from(value: BigGenre) -> Self {
        match value {
            BigGenre::Unselected => 0,
            BigGenre::Renai => 1,
            BigGenre::Fantasy => 2,
            BigGenre::Bungei => 3,
            BigGenre::Sf => 4,
            BigGenre::Sonota => 99,
            BigGenre::NonGenre => 98,
        }
    }
}

impl TryFrom<u64> for BigGenre {
    type Error = NarouError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Unselected),
            1 => Ok(Self::Renai),
            2 => Ok(Self::Fantasy),
            3 => Ok(Self::Bungei),
            4 => Ok(Self::Sf),
            99 => Ok(Self::Sonota),
            98 => Ok(Self::NonGenre),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "biggenre",
                value: value.to_string(),
            }),
        }
    }
}
macros::cascade_tryfrom_unsigned!(BigGenre);

impl TryFrom<i64> for BigGenre {
    type Error = NarouError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value < 0 {
            return Err(NarouError::I64ConversionError);
        }
        Self::try_from(value as u64)
    }
}
macros::cascade_tryfrom_signed!(BigGenre);

impl fmt::Display for BigGenre {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let i: u64 = (*self).into();
        write!(f, "{}", i)
    }
}

impl FromStr for BigGenre {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from(s.parse::<u64>()?)
    }
}

impl<'de> Deserialize<'de> for BigGenre {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(IntEnumVisitor::<Self>::new("0, 1, 2, 3, 4, 99, 98"))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_test::{Token, assert_de_tokens, assert_de_tokens_error, assert_tokens};

    use super::*;
    use crate::utils::serde::dashed_list;

    const VARIANTS: &[(BigGenre, &str)] = &[
        (BigGenre::Unselected, "0"),
        (BigGenre::Renai, "1"),
        (BigGenre::Fantasy, "2"),
        (BigGenre::Bungei, "3"),
        (BigGenre::Sf, "4"),
        (BigGenre::Sonota, "99"),
        (BigGenre::NonGenre, "98"),
    ];

    #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(default)]
    struct MockRequest {
        #[serde(
            rename = "biggenre",
            skip_serializing_if = "HashSet::is_empty",
            with = "dashed_list"
        )]
        biggenres: HashSet<BigGenre>,
    }

    #[test]
    fn biggenre_ser_de() {
        for &(variant, expected) in VARIANTS {
            assert_tokens(&variant, &[Token::U64(expected.parse().unwrap())]);
        }
    }

    #[test]
    fn biggenre_de_str() {
        for &(variant, expected) in VARIANTS {
            assert_de_tokens(&variant, &[Token::Str(&expected)]);
        }
    }

    #[test]
    fn biggenre_de_invalid() {
        let invalid_ints = ["5", "6", "7", "10", "97", "100", "999"];
        let invalid_strs = ["-1", "-98", "true", "false", "null", "[]", "{}"];

        for &invalid in &invalid_ints {
            assert_de_tokens_error::<BigGenre>(
                &[Token::U64(invalid.parse().unwrap())],
                &format!("invalid biggenre value: {}", &invalid),
            );
            assert_de_tokens_error::<BigGenre>(
                &[Token::Str(invalid)],
                &format!("invalid biggenre value: {}", &invalid),
            );
        }

        for &invalid in &invalid_strs {
            assert_de_tokens_error::<BigGenre>(
                &[Token::Str(invalid)],
                "invalid digit found in string",
            );
        }
    }

    #[test]
    fn biggenre_request_ser_de() {
        let mut req = MockRequest {
            biggenres: HashSet::new(),
        };
        assert_tokens(
            &req,
            &[
                Token::Struct {
                    name: "MockRequest",
                    len: 0,
                },
                Token::StructEnd,
            ],
        );

        for &(variant, _) in VARIANTS {
            req.biggenres.insert(variant);
        }

        let expected_dashed_list = dashed_list::to_dashed_list_str(&req.biggenres).unwrap();
        let expected_tokens = [
            Token::Struct {
                name: "MockRequest",
                len: 1,
            },
            Token::Str("biggenre"),
            Token::Str(expected_dashed_list.leak()),
            Token::StructEnd,
        ];

        assert_tokens(&req, &expected_tokens);
    }
}
