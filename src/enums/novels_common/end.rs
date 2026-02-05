use serde::{Deserialize, Deserializer, Serialize};
use std::{fmt, str::FromStr};

use crate::{
    error::NarouError,
    utils::{de::IntEnumVisitor, macros},
};

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq, Serialize)]
#[serde(into = "u64")]
pub enum End {
    KanketsuOrTanpen,
    Rensai,
}

impl From<End> for u64 {
    fn from(value: End) -> Self {
        match value {
            End::KanketsuOrTanpen => 0,
            End::Rensai => 1,
        }
    }
}

impl TryFrom<u64> for End {
    type Error = NarouError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::KanketsuOrTanpen),
            1 => Ok(Self::Rensai),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "end",
                value: value.to_string(),
            }),
        }
    }
}
macros::cascade_tryfrom_unsigned!(End);

impl TryFrom<i64> for End {
    type Error = NarouError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value < 0 {
            return Err(NarouError::I64ConversionError);
        }
        Self::try_from(value as u64)
    }
}
macros::cascade_tryfrom_signed!(End);

impl fmt::Display for End {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let i: u64 = (*self).into();
        write!(f, "{}", i)
    }
}

impl FromStr for End {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from(s.parse::<u64>()?)
    }
}

impl<'de> Deserialize<'de> for End {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(IntEnumVisitor::<Self>::new("0, 1"))
    }
}

#[cfg(test)]
mod tests {
    use serde_test::{Token, assert_de_tokens, assert_de_tokens_error, assert_tokens};

    use super::*;

    const VARIANTS: &[(End, &str)] = &[(End::KanketsuOrTanpen, "0"), (End::Rensai, "1")];

    #[test]
    fn end_ser_de() {
        for &(variant, expected) in VARIANTS {
            assert_tokens(&variant, &[Token::U64(expected.parse().unwrap())]);
        }
    }

    #[test]
    fn end_de_str() {
        for &(variant, expected) in VARIANTS {
            assert_de_tokens(&variant, &[Token::Str(&expected)]);
        }
    }

    #[test]
    fn end_de_invalid() {
        let invalid_ints = ["3", "5", "7", "10", "97", "100", "999"];
        let invalid_strs = ["-1", "-98", "true", "false", "null", "[]", "{}"];

        for &invalid in &invalid_ints {
            assert_de_tokens_error::<End>(
                &[Token::U64(invalid.parse().unwrap())],
                &format!("invalid end value: {}", &invalid),
            );
            assert_de_tokens_error::<End>(
                &[Token::Str(invalid)],
                &format!("invalid end value: {}", &invalid),
            );
        }

        for &invalid in &invalid_strs {
            assert_de_tokens_error::<End>(&[Token::Str(invalid)], "invalid digit found in string");
        }
    }
}
