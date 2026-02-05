use crate::{
    error::NarouError,
    utils::{de::IntEnumVisitor, macros},
};
use serde::{Deserialize, Deserializer, Serialize};
use std::{fmt, str::FromStr};

/// Genre
#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq, Serialize)]
#[serde(into = "u64")]
pub enum Genre {
    /// Unselected
    Unselected,
    /// Another world [Romance]
    RenaiIsekai,
    /// Real world [Romance]
    RenaiGenjitsusekai,
    /// High fantasy [Fantasy]
    FantasyHigh,
    /// Low fantasy [Fantasy]
    FantasyLow,
    /// Pure literature [Literature]
    BungeiJyunbungei,
    /// Human drama [Literature]
    BungeiHumanDrama,
    /// History [Literature]
    BungeiHistory,
    /// Mystery [Literature]
    BungeiSuiri,
    /// Horror [Literature]
    BungeiHorror,
    /// Action [Literature]
    BungeiAction,
    /// Comedy [Literature]
    BungeiComedy,
    /// VR game [SF]
    SfVrgame,
    /// Space [SF]
    SfSpace,
    /// Speculative science [SF]
    SfKuusoukagaku,
    /// Panic [SF]
    SfPanic,
    /// Fairy tale [Other]
    SonotaDouwa,
    /// Poetry [Other]
    SonotaShi,
    /// Essay [Other]
    SonotaEssei,
    /// Replay [Other]
    SonotaReplay,
    /// Other [Other]
    SonotaSonota,
    /// No genre [No genre]
    NonGenre,
}

impl From<Genre> for u64 {
    fn from(value: Genre) -> Self {
        match value {
            Genre::Unselected => 0,
            Genre::RenaiIsekai => 101,
            Genre::RenaiGenjitsusekai => 102,
            Genre::FantasyHigh => 201,
            Genre::FantasyLow => 202,
            Genre::BungeiJyunbungei => 301,
            Genre::BungeiHumanDrama => 302,
            Genre::BungeiHistory => 303,
            Genre::BungeiSuiri => 304,
            Genre::BungeiHorror => 305,
            Genre::BungeiAction => 306,
            Genre::BungeiComedy => 307,
            Genre::SfVrgame => 401,
            Genre::SfSpace => 402,
            Genre::SfKuusoukagaku => 403,
            Genre::SfPanic => 404,
            Genre::SonotaDouwa => 9901,
            Genre::SonotaShi => 9902,
            Genre::SonotaEssei => 9903,
            Genre::SonotaReplay => 9904,
            Genre::SonotaSonota => 9999,
            Genre::NonGenre => 9801,
        }
    }
}

impl TryFrom<u64> for Genre {
    type Error = NarouError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Unselected),
            101 => Ok(Self::RenaiIsekai),
            102 => Ok(Self::RenaiGenjitsusekai),
            201 => Ok(Self::FantasyHigh),
            202 => Ok(Self::FantasyLow),
            301 => Ok(Self::BungeiJyunbungei),
            302 => Ok(Self::BungeiHumanDrama),
            303 => Ok(Self::BungeiHistory),
            304 => Ok(Self::BungeiSuiri),
            305 => Ok(Self::BungeiHorror),
            306 => Ok(Self::BungeiAction),
            307 => Ok(Self::BungeiComedy),
            401 => Ok(Self::SfVrgame),
            402 => Ok(Self::SfSpace),
            403 => Ok(Self::SfKuusoukagaku),
            404 => Ok(Self::SfPanic),
            9901 => Ok(Self::SonotaDouwa),
            9902 => Ok(Self::SonotaShi),
            9903 => Ok(Self::SonotaEssei),
            9904 => Ok(Self::SonotaReplay),
            9999 => Ok(Self::SonotaSonota),
            9801 => Ok(Self::NonGenre),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "genre",
                value: value.to_string(),
            }),
        }
    }
}
macros::cascade_tryfrom_unsigned!(Genre);

impl TryFrom<i64> for Genre {
    type Error = NarouError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value < 0 {
            return Err(NarouError::I64ConversionError);
        }
        Self::try_from(value as u64)
    }
}
macros::cascade_tryfrom_signed!(Genre);

impl fmt::Display for Genre {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let i: u64 = (*self).into();
        write!(f, "{}", i)
    }
}

impl FromStr for Genre {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from(s.parse::<u64>()?)
    }
}

impl<'de> Deserialize<'de> for Genre {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(IntEnumVisitor::<Self>::new("0, 101, 102, 201, 202, 301, 302, 303, 304, 305, 306, 307, 401, 402, 403, 404, 9801, 9901, 9902, 9903, 9904, 9999"))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_test::{Token, assert_de_tokens, assert_de_tokens_error, assert_tokens};

    use super::*;
    use crate::utils::serde::dashed_list;

    const VARIANTS: &[(Genre, &str)] = &[
        (Genre::Unselected, "0"),
        (Genre::RenaiIsekai, "101"),
        (Genre::RenaiGenjitsusekai, "102"),
        (Genre::FantasyHigh, "201"),
        (Genre::FantasyLow, "202"),
        (Genre::BungeiJyunbungei, "301"),
        (Genre::BungeiHumanDrama, "302"),
        (Genre::BungeiHistory, "303"),
        (Genre::BungeiSuiri, "304"),
        (Genre::BungeiHorror, "305"),
        (Genre::BungeiAction, "306"),
        (Genre::BungeiComedy, "307"),
        (Genre::SfVrgame, "401"),
        (Genre::SfSpace, "402"),
        (Genre::SfKuusoukagaku, "403"),
        (Genre::SfPanic, "404"),
        (Genre::SonotaDouwa, "9901"),
        (Genre::SonotaShi, "9902"),
        (Genre::SonotaEssei, "9903"),
        (Genre::SonotaReplay, "9904"),
        (Genre::SonotaSonota, "9999"),
        (Genre::NonGenre, "9801"),
    ];

    #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(default)]
    struct MockRequest {
        #[serde(
            rename = "genre",
            skip_serializing_if = "HashSet::is_empty",
            with = "dashed_list"
        )]
        genres: HashSet<Genre>,
    }

    #[test]
    fn genre_ser_de() {
        for &(variant, expected) in VARIANTS {
            assert_tokens(&variant, &[Token::U64(expected.parse().unwrap())]);
        }
    }

    #[test]
    fn genre_de_str() {
        for &(variant, expected) in VARIANTS {
            assert_de_tokens(&variant, &[Token::Str(expected)]);
        }
    }

    #[test]
    fn genre_de_invalid() {
        let invalid_ints = ["5", "99", "100", "200", "300", "500", "9800"];
        let invalid_strs = ["-1", "-98", "true", "false", "null", "[]", "{}"];

        for &invalid in &invalid_ints {
            assert_de_tokens_error::<Genre>(
                &[Token::U64(invalid.parse().unwrap())],
                &format!("invalid genre value: {}", &invalid),
            );
            assert_de_tokens_error::<Genre>(
                &[Token::Str(invalid)],
                &format!("invalid genre value: {}", &invalid),
            );
        }

        for &invalid in &invalid_strs {
            assert_de_tokens_error::<Genre>(
                &[Token::Str(invalid)],
                "invalid digit found in string",
            );
        }
    }

    #[test]
    fn genre_request_ser_de() {
        let mut req = MockRequest {
            genres: HashSet::new(),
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
            req.genres.insert(variant);
        }

        let expected_dashed_list = dashed_list::to_dashed_list_str(&req.genres).unwrap();
        let expected_tokens = [
            Token::Struct {
                name: "MockRequest",
                len: 1,
            },
            Token::Str("genre"),
            Token::Str(expected_dashed_list.leak()),
            Token::StructEnd,
        ];

        assert_tokens(&req, &expected_tokens);
    }
}
