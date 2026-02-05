use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

use crate::{error::NarouError, utils::de::StrVisitor};

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum UserOrder {
    New,
    NovelCount,
    ReviewCount,
    NovelLength,
    GlobalPoints,
    Old,
}

impl fmt::Display for UserOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::New => "new",
            Self::NovelCount => "novelcount",
            Self::ReviewCount => "reviewcount",
            Self::NovelLength => "novellength",
            Self::GlobalPoints => "globalpoints",
            Self::Old => "old",
        };

        write!(f, "{s}")
    }
}

impl FromStr for UserOrder {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "new" => Ok(Self::New),
            "novelcount" => Ok(Self::NovelCount),
            "reviewcount" => Ok(Self::ReviewCount),
            "novellength" => Ok(Self::NovelLength),
            "globalpoints" => Ok(Self::GlobalPoints),
            "old" => Ok(Self::Old),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "user_order",
                value: s.to_string(),
            }),
        }
    }
}

impl Serialize for UserOrder {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for UserOrder {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_str(StrVisitor::<Self>::new("user_order"))
    }
}

#[cfg(test)]
mod tests {
    use serde_test::{Token, assert_de_tokens_error, assert_tokens};

    use super::*;

    const VARIANTS: &[(UserOrder, &str)] = &[
        (UserOrder::New, "new"),
        (UserOrder::NovelCount, "novelcount"),
        (UserOrder::ReviewCount, "reviewcount"),
        (UserOrder::NovelLength, "novellength"),
        (UserOrder::GlobalPoints, "globalpoints"),
        (UserOrder::Old, "old"),
    ];

    #[test]
    fn user_order_output_ser_de() {
        for &(variant, expected) in VARIANTS {
            assert_tokens(&variant, &[Token::Str(&expected)]);
        }
    }

    #[test]
    fn user_order_de_invalid() {
        let invalid_strs = ["xx", "z", "123", "foo", "neww", "noveIlength", "n", "OLD"];

        for &invalid in &invalid_strs {
            let expected_msg = format!("invalid user_order value: {}", invalid);
            assert_de_tokens_error::<UserOrder>(&[Token::Str(invalid)], &expected_msg);
        }
    }
}
