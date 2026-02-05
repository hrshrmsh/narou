use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

use crate::{error::NarouError, utils::de::StrVisitor};

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum Encoding {
    YAML,
    JSON,
    PHP,
    ATOM,
    JSONP,
}

impl fmt::Display for Encoding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::YAML => "yaml",
            Self::JSON => "json",
            Self::PHP => "php",
            Self::ATOM => "atom",
            Self::JSONP => "jsonp",
        };
        write!(f, "{s}")
    }
}

impl FromStr for Encoding {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "yaml" => Ok(Self::YAML),
            "json" => Ok(Self::JSON),
            "php" => Ok(Self::PHP),
            "atom" => Ok(Self::ATOM),
            "jsonp" => Ok(Self::JSONP),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "encoding",
                value: s.to_string(),
            }),
        }
    }
}

impl Serialize for Encoding {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Encoding {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_str(StrVisitor::<Self>::new("encoding"))
    }
}

#[cfg(test)]
mod tests {
    use serde_test::{Token, assert_de_tokens_error, assert_tokens};

    use super::*;

    const VARIANTS: &[(Encoding, &str)] = &[
        (Encoding::YAML, "yaml"),
        (Encoding::JSON, "json"),
        (Encoding::PHP, "php"),
        (Encoding::ATOM, "atom"),
        (Encoding::JSONP, "jsonp"),
    ];

    #[test]
    fn encoding_ser_de() {
        for &(variant, expected) in VARIANTS {
            assert_tokens(&variant, &[Token::Str(expected)]);
        }
    }

    #[test]
    fn encoding_de_invalid() {
        let invalid_strs = ["xx", "z", "123", "foo", "atomp", "yam", "PHP", "pjson"];

        for &invalid in &invalid_strs {
            let expected_msg = format!("invalid encoding value: {}", invalid);
            assert_de_tokens_error::<Encoding>(&[Token::Str(invalid)], &expected_msg);
        }
    }
}
