use std::{fmt, str::FromStr};

use crate::{
    error::NarouError,
    utils::{de::IntEnumVisitor, macros},
};
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, Serialize)]
#[serde(into = "u64")]
pub enum NovelType {
    /// Serialized
    Rensai,
    /// Short story
    Tanpen,
}

impl From<NovelType> for u64 {
    fn from(value: NovelType) -> Self {
        match value {
            NovelType::Rensai => 1,
            NovelType::Tanpen => 2,
        }
    }
}

impl TryFrom<u64> for NovelType {
    type Error = NarouError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Rensai),
            2 => Ok(Self::Tanpen),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "novel_type",
                value: value.to_string(),
            }),
        }
    }
}
macros::cascade_tryfrom_unsigned!(NovelType);

impl TryFrom<i64> for NovelType {
    type Error = NarouError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value < 0 {
            return Err(NarouError::I64ConversionError);
        }
        Self::try_from(value as u64)
    }
}
macros::cascade_tryfrom_signed!(NovelType);

impl fmt::Display for NovelType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let i: u64 = (*self).into();
        write!(f, "{}", i)
    }
}

impl FromStr for NovelType {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from(s.parse::<u64>()?)
    }
}

impl<'de> Deserialize<'de> for NovelType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(IntEnumVisitor::<Self>::new("1, 2"))
    }
}

#[cfg(test)]
mod tests {
    use serde_test::{Token, assert_de_tokens, assert_de_tokens_error, assert_tokens};

    use super::*;

    const VARIANTS: &[(NovelType, &str)] = &[(NovelType::Rensai, "1"), (NovelType::Tanpen, "2")];

    #[test]
    fn novel_type_ser_de() {
        for &(variant, expected) in VARIANTS {
            assert_tokens(&variant, &[Token::U64(expected.parse().unwrap())]);
        }
    }

    #[test]
    fn novel_type_de_str() {
        for &(variant, expected) in VARIANTS {
            assert_de_tokens(&variant, &[Token::Str(&expected)]);
        }
    }

    #[test]
    fn novel_type_de_invalid() {
        let invalid_ints = ["0", "5", "7", "10", "97", "100", "999"];
        let invalid_strs = ["-1", "-98", "true", "false", "null", "[]", "{}"];

        for &invalid in &invalid_ints {
            assert_de_tokens_error::<NovelType>(
                &[Token::U64(invalid.parse().unwrap())],
                &format!("invalid novel_type value: {}", &invalid),
            );
            assert_de_tokens_error::<NovelType>(
                &[Token::Str(invalid)],
                &format!("invalid novel_type value: {}", &invalid),
            );
        }

        for &invalid in &invalid_strs {
            assert_de_tokens_error::<NovelType>(
                &[Token::Str(invalid)],
                "invalid digit found in string",
            );
        }
    }
}
