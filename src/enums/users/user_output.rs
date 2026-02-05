use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

use crate::{error::NarouError, utils::de::StrVisitor};

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum UserOutput {
    UserId,
    Name,
    Yomikata,
    FirstCharacter,
    NovelCount,
    ReviewCount,
    NovelLength,
    GlobalPoints,
}

impl fmt::Display for UserOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserId => "u",
            Self::Name => "n",
            Self::Yomikata => "y",
            Self::FirstCharacter => "1",
            Self::NovelCount => "nc",
            Self::ReviewCount => "rc",
            Self::NovelLength => "nl",
            Self::GlobalPoints => "sg",
        };
        write!(f, "{s}")
    }
}

impl FromStr for UserOutput {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "u" => Ok(Self::UserId),
            "n" => Ok(Self::Name),
            "y" => Ok(Self::Yomikata),
            "1" => Ok(Self::FirstCharacter),
            "nc" => Ok(Self::NovelCount),
            "rc" => Ok(Self::ReviewCount),
            "nl" => Ok(Self::NovelLength),
            "sg" => Ok(Self::GlobalPoints),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "user output",
                value: s.to_string(),
            }),
        }
    }
}

impl Serialize for UserOutput {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for UserOutput {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_str(StrVisitor::<Self>::new("user_output"))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_test::{Token, assert_de_tokens_error, assert_tokens};

    use super::*;
    use crate::utils::serde::dashed_list;

    const VARIANTS: &[(UserOutput, &str)] = &[
        (UserOutput::UserId, "u"),
        (UserOutput::Name, "n"),
        (UserOutput::Yomikata, "y"),
        (UserOutput::FirstCharacter, "1"),
        (UserOutput::NovelCount, "nc"),
        (UserOutput::ReviewCount, "rc"),
        (UserOutput::NovelLength, "nl"),
        (UserOutput::GlobalPoints, "sg"),
    ];

    #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(default)]
    struct MockRequest {
        #[serde(
            rename = "of",
            skip_serializing_if = "HashSet::is_empty",
            with = "dashed_list"
        )]
        output_format: HashSet<UserOutput>,
    }

    #[test]
    fn user_output_output_ser_de() {
        for &(variant, expected) in VARIANTS {
            assert_tokens(&variant, &[Token::Str(&expected)]);
        }
    }

    #[test]
    fn user_output_output_de_invalid() {
        let invalid_strs = ["xx", "z", "123", "foo", "sgg", "g", "one", "RC"];

        for &invalid in &invalid_strs {
            let expected_msg = format!("invalid user output value: {}", invalid);
            assert_de_tokens_error::<UserOutput>(&[Token::Str(invalid)], &expected_msg);
        }
    }

    #[test]
    fn user_output_output_request_ser_de() {
        let mut req = MockRequest {
            output_format: HashSet::new(),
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
            req.output_format.insert(variant);
        }

        let expected_dashed_list = dashed_list::to_dashed_list_str(&req.output_format).unwrap();
        let expected_tokens = [
            Token::Struct {
                name: "MockRequest",
                len: 1,
            },
            Token::Str("of"),
            Token::Str(expected_dashed_list.leak()),
            Token::StructEnd,
        ];

        assert_tokens(&req, &expected_tokens);
    }
}
