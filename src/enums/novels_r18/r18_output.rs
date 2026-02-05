use serde::{Deserialize, Serialize};

use std::{fmt, str::FromStr};

use crate::{error::NarouError, utils::de::StrVisitor};

/// Output parameters
#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum R18Output {
    Title,
    NCode,
    UserId,
    Writer,
    Story,
    NocGenre, // r18 only
    Keyword,
    Gensaku, // currently unused
    GeneralFirstUp,
    GeneralLastUp,
    NovelType,
    End,
    GeneralAllNo,
    Length,
    Time,
    IsStop,
    IsR15,
    IsBl,
    IsGl,
    IsZankoku,
    IsTensei,
    IsTenni,
    GlobalPoint,
    DailyPoint,
    WeeklyPoint,
    MonthlyPoint,
    QuarterPoint,
    YearlyPoint,
    FavNovelCnt,
    ImpressionCnt,
    ReviewCnt,
    AllPoint,
    AllHyokaCnt,
    SasieCnt,
    Kaiwaritu,
    NovelUpdatedAt,
    UpdatedAt,
}

impl fmt::Display for R18Output {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Title => "t",
            Self::NCode => "n",
            Self::UserId => "u",
            Self::Writer => "w",
            Self::Story => "s",
            Self::NocGenre => "ng",
            Self::Gensaku => "gensaku",
            Self::Keyword => "k",
            Self::GeneralFirstUp => "gf",
            Self::GeneralLastUp => "gl",
            Self::NovelType => "nt",
            Self::End => "e",
            Self::GeneralAllNo => "ga",
            Self::Length => "l",
            Self::Time => "ti",
            Self::IsStop => "i",
            Self::IsR15 => "ir",
            Self::IsBl => "ibl",
            Self::IsGl => "igl",
            Self::IsZankoku => "izk",
            Self::IsTensei => "its",
            Self::IsTenni => "iti",
            Self::GlobalPoint => "gp",
            Self::DailyPoint => "dp",
            Self::WeeklyPoint => "wp",
            Self::MonthlyPoint => "mp",
            Self::QuarterPoint => "qp",
            Self::YearlyPoint => "yp",
            Self::FavNovelCnt => "f",
            Self::ImpressionCnt => "imp",
            Self::ReviewCnt => "r",
            Self::AllPoint => "a",
            Self::AllHyokaCnt => "ah",
            Self::SasieCnt => "sa",
            Self::Kaiwaritu => "ka",
            Self::NovelUpdatedAt => "nu",
            Self::UpdatedAt => "ua",
        };

        write!(f, "{s}")
    }
}

impl FromStr for R18Output {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "t" => Ok(Self::Title),
            "n" => Ok(Self::NCode),
            "u" => Ok(Self::UserId),
            "w" => Ok(Self::Writer),
            "s" => Ok(Self::Story),
            "ng" => Ok(Self::NocGenre),
            "k" => Ok(Self::Keyword),
            "gensaku" => Ok(Self::Gensaku),
            "gf" => Ok(Self::GeneralFirstUp),
            "gl" => Ok(Self::GeneralLastUp),
            "nt" => Ok(Self::NovelType),
            "e" => Ok(Self::End),
            "ga" => Ok(Self::GeneralAllNo),
            "l" => Ok(Self::Length),
            "ti" => Ok(Self::Time),
            "i" => Ok(Self::IsStop),
            "ir" => Ok(Self::IsR15),
            "ibl" => Ok(Self::IsBl),
            "igl" => Ok(Self::IsGl),
            "izk" => Ok(Self::IsZankoku),
            "its" => Ok(Self::IsTensei),
            "iti" => Ok(Self::IsTenni),
            "gp" => Ok(Self::GlobalPoint),
            "dp" => Ok(Self::DailyPoint),
            "wp" => Ok(Self::WeeklyPoint),
            "mp" => Ok(Self::MonthlyPoint),
            "qp" => Ok(Self::QuarterPoint),
            "yp" => Ok(Self::YearlyPoint),
            "f" => Ok(Self::FavNovelCnt),
            "imp" => Ok(Self::ImpressionCnt),
            "r" => Ok(Self::ReviewCnt),
            "a" => Ok(Self::AllPoint),
            "ah" => Ok(Self::AllHyokaCnt),
            "sa" => Ok(Self::SasieCnt),
            "ka" => Ok(Self::Kaiwaritu),
            "nu" => Ok(Self::NovelUpdatedAt),
            "ua" => Ok(Self::UpdatedAt),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "output",
                value: s.to_string(),
            }),
        }
    }
}

impl Serialize for R18Output {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for R18Output {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_str(StrVisitor::<Self>::new("r18_output"))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_test::{Token, assert_de_tokens_error, assert_tokens};

    use super::*;
    use crate::utils::serde::dashed_list;

    const VARIANTS: &[(R18Output, &str)] = &[
        (R18Output::Title, "t"),
        (R18Output::NCode, "n"),
        (R18Output::UserId, "u"),
        (R18Output::Writer, "w"),
        (R18Output::Story, "s"),
        (R18Output::NocGenre, "ng"),
        (R18Output::Keyword, "k"),
        (R18Output::Gensaku, "gensaku"),
        (R18Output::GeneralFirstUp, "gf"),
        (R18Output::GeneralLastUp, "gl"),
        (R18Output::NovelType, "nt"),
        (R18Output::End, "e"),
        (R18Output::GeneralAllNo, "ga"),
        (R18Output::Length, "l"),
        (R18Output::Time, "ti"),
        (R18Output::IsStop, "i"),
        (R18Output::IsR15, "ir"),
        (R18Output::IsBl, "ibl"),
        (R18Output::IsGl, "igl"),
        (R18Output::IsZankoku, "izk"),
        (R18Output::IsTensei, "its"),
        (R18Output::IsTenni, "iti"),
        (R18Output::GlobalPoint, "gp"),
        (R18Output::DailyPoint, "dp"),
        (R18Output::WeeklyPoint, "wp"),
        (R18Output::MonthlyPoint, "mp"),
        (R18Output::QuarterPoint, "qp"),
        (R18Output::YearlyPoint, "yp"),
        (R18Output::FavNovelCnt, "f"),
        (R18Output::ImpressionCnt, "imp"),
        (R18Output::ReviewCnt, "r"),
        (R18Output::AllPoint, "a"),
        (R18Output::AllHyokaCnt, "ah"),
        (R18Output::SasieCnt, "sa"),
        (R18Output::Kaiwaritu, "ka"),
        (R18Output::NovelUpdatedAt, "nu"),
        (R18Output::UpdatedAt, "ua"),
    ];

    #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(default)]
    struct MockRequest {
        #[serde(
            rename = "of",
            skip_serializing_if = "HashSet::is_empty",
            with = "dashed_list"
        )]
        output_format: HashSet<R18Output>,
    }

    #[test]
    fn r18_output_ser_de() {
        for &(variant, expected) in VARIANTS {
            assert_tokens(&variant, &[Token::Str(&expected)]);
        }
    }

    #[test]
    fn r18_output_de_invalid() {
        let invalid_strs = ["xx", "z", "123", "foo", "gensak", "g", "bg", "UA"];

        for &invalid in &invalid_strs {
            let expected_msg = format!("invalid output value: {}", invalid);
            assert_de_tokens_error::<R18Output>(&[Token::Str(invalid)], &expected_msg);
        }
    }

    #[test]
    fn r18_output_request_ser_de() {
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
