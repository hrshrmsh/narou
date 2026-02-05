use std::{fmt, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize};

use crate::{
    error::NarouError,
    utils::{de::IntEnumVisitor, macros},
};

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq, Serialize)]
#[serde(into = "u64")]
pub enum Buntai {
    /// No indentation, many consecutive line breaks
    NoJisageKaigyoOoi,
    /// No indentation, average line breaks
    NoJisageKaigyoHutsuu,
    /// Proper indentation, many consecutive line breaks
    JisageKaigyoOoi,
    /// Proper indentation, average line breaks
    JisageKaigyoHutsuu,
}

impl From<Buntai> for u64 {
    fn from(value: Buntai) -> Self {
        match value {
            Buntai::NoJisageKaigyoOoi => 1,
            Buntai::NoJisageKaigyoHutsuu => 2,
            Buntai::JisageKaigyoOoi => 4,
            Buntai::JisageKaigyoHutsuu => 6,
        }
    }
}

impl TryFrom<u64> for Buntai {
    type Error = NarouError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::NoJisageKaigyoOoi),
            2 => Ok(Self::NoJisageKaigyoHutsuu),
            4 => Ok(Self::JisageKaigyoOoi),
            6 => Ok(Self::JisageKaigyoHutsuu),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "buntai",
                value: value.to_string(),
            }),
        }
    }
}
macros::cascade_tryfrom_unsigned!(Buntai);

impl TryFrom<i64> for Buntai {
    type Error = NarouError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value < 0 {
            return Err(NarouError::I64ConversionError);
        }
        Self::try_from(value as u64)
    }
}
macros::cascade_tryfrom_signed!(Buntai);

impl fmt::Display for Buntai {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let i: u64 = (*self).into();
        write!(f, "{}", i)
    }
}

impl FromStr for Buntai {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from(s.parse::<u64>()?)
    }
}

impl<'de> Deserialize<'de> for Buntai {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(IntEnumVisitor::<Self>::new("1, 2, 4, 6"))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_test::{Token, assert_de_tokens, assert_de_tokens_error, assert_tokens};

    use super::*;
    use crate::utils::serde::dashed_list;

    const VARIANTS: &[(Buntai, &str)] = &[
        (Buntai::NoJisageKaigyoOoi, "1"),
        (Buntai::NoJisageKaigyoHutsuu, "2"),
        (Buntai::JisageKaigyoOoi, "4"),
        (Buntai::JisageKaigyoHutsuu, "6"),
    ];

    #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(default)]
    struct MockRequest {
        #[serde(
            skip_serializing_if = "HashSet::is_empty",
            with = "crate::utils::serde::dashed_list"
        )]
        buntai: HashSet<Buntai>,
    }

    #[test]
    fn buntai_ser_de() {
        for &(variant, expected) in VARIANTS {
            assert_tokens(&variant, &[Token::U64(expected.parse().unwrap())]);
        }
    }

    #[test]
    fn buntai_de_str() {
        for &(variant, expected) in VARIANTS {
            assert_de_tokens(&variant, &[Token::Str(&expected)]);
        }
    }

    #[test]
    fn buntai_de_invalid() {
        let invalid_ints = ["3", "5", "7", "10", "97", "100", "999"];
        let invalid_strs = ["-1", "-98", "true", "false", "null", "[]", "{}"];

        for &invalid in &invalid_ints {
            assert_de_tokens_error::<Buntai>(
                &[Token::U64(invalid.parse().unwrap())],
                &format!("invalid buntai value: {}", &invalid),
            );
            assert_de_tokens_error::<Buntai>(
                &[Token::Str(invalid)],
                &format!("invalid buntai value: {}", &invalid),
            );
        }

        for &invalid in &invalid_strs {
            assert_de_tokens_error::<Buntai>(
                &[Token::Str(invalid)],
                "invalid digit found in string",
            );
        }
    }

    #[test]
    fn buntai_request_ser_de() {
        let mut req = MockRequest {
            buntai: HashSet::new(),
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
            req.buntai.insert(variant);
        }

        let expected_dashed_list = dashed_list::to_dashed_list_str(&req.buntai).unwrap();
        let expected_tokens = [
            Token::Struct {
                name: "MockRequest",
                len: 1,
            },
            Token::Str("buntai"),
            Token::Str(expected_dashed_list.leak()),
            Token::StructEnd,
        ];

        assert_tokens(&req, &expected_tokens);
    }
}
