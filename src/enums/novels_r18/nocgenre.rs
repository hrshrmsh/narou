use crate::{
    error::NarouError,
    utils::{de::IntEnumVisitor, macros},
};
use serde::{Deserialize, Deserializer, Serialize};
use std::{fmt, str::FromStr};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, Serialize)]
#[serde(into = "u64")]
pub enum NocGenre {
    Nocturne,
    Moonlight,
    MoonlightBL,
    Midnight,
}

impl From<NocGenre> for u64 {
    fn from(value: NocGenre) -> Self {
        match value {
            NocGenre::Nocturne => 1,
            NocGenre::Moonlight => 2,
            NocGenre::MoonlightBL => 3,
            NocGenre::Midnight => 4,
        }
    }
}

impl TryFrom<u64> for NocGenre {
    type Error = NarouError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Nocturne),
            2 => Ok(Self::Moonlight),
            3 => Ok(Self::MoonlightBL),
            4 => Ok(Self::Midnight),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "nocgenre",
                value: value.to_string(),
            }),
        }
    }
}
macros::cascade_tryfrom_unsigned!(NocGenre);

impl TryFrom<i64> for NocGenre {
    type Error = NarouError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value < 0 {
            return Err(NarouError::I64ConversionError);
        }
        Self::try_from(value as u64)
    }
}
macros::cascade_tryfrom_signed!(NocGenre);

impl fmt::Display for NocGenre {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let i: u64 = (*self).into();
        write!(f, "{}", i)
    }
}

impl FromStr for NocGenre {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from(s.parse::<u64>()?)
    }
}

impl<'de> Deserialize<'de> for NocGenre {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(IntEnumVisitor::<Self>::new("1, 2, 3, 4"))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_test::{Token, assert_de_tokens, assert_de_tokens_error, assert_tokens};

    use super::*;
    use crate::utils::serde::dashed_list;

    const VARIANTS: &[(NocGenre, &str)] = &[
        (NocGenre::Nocturne, "1"),
        (NocGenre::Moonlight, "2"),
        (NocGenre::MoonlightBL, "3"),
        (NocGenre::Midnight, "4"),
    ];

    #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(default)]
    struct MockRequest {
        #[serde(
            rename = "nocgenre",
            skip_serializing_if = "HashSet::is_empty",
            with = "dashed_list"
        )]
        nocgenres: HashSet<NocGenre>,
    }

    #[test]
    fn nocgenre_ser_de() {
        for &(variant, expected) in VARIANTS {
            assert_tokens(&variant, &[Token::U64(expected.parse().unwrap())]);
        }
    }

    #[test]
    fn nocgenre_de_str() {
        for &(variant, expected) in VARIANTS {
            assert_de_tokens(&variant, &[Token::Str(expected)]);
        }
    }

    #[test]
    fn nocgenre_de_invalid() {
        let invalid_ints = ["0", "5", "100", "200", "300", "500", "9800"];
        let invalid_strs = ["-1", "-98", "true", "false", "null", "[]", "{}"];

        for &invalid in &invalid_ints {
            assert_de_tokens_error::<NocGenre>(
                &[Token::U64(invalid.parse().unwrap())],
                &format!("invalid nocgenre value: {}", &invalid),
            );
            assert_de_tokens_error::<NocGenre>(
                &[Token::Str(invalid)],
                &format!("invalid nocgenre value: {}", &invalid),
            );
        }

        for &invalid in &invalid_strs {
            assert_de_tokens_error::<NocGenre>(
                &[Token::Str(invalid)],
                "invalid digit found in string",
            );
        }
    }

    #[test]
    fn nocgenre_request_ser_de() {
        let mut req = MockRequest {
            nocgenres: HashSet::new(),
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
            req.nocgenres.insert(variant);
        }

        let expected_dashed_list = dashed_list::to_dashed_list_str(&req.nocgenres).unwrap();
        let expected_tokens = [
            Token::Struct {
                name: "MockRequest",
                len: 1,
            },
            Token::Str("nocgenre"),
            Token::Str(expected_dashed_list.leak()),
            Token::StructEnd,
        ];

        assert_tokens(&req, &expected_tokens);
    }
}
