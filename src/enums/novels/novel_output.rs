use serde::{Deserialize, Serialize};

use std::{fmt, str::FromStr};

use crate::{error::NarouError, utils::de::StrVisitor};

/// Output parameters
#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum NovelOutput {
    Title,
    NCode,
    UserId,
    Writer,
    Story,
    BigGenre,
    Genre,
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

impl fmt::Display for NovelOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Title => "t",
            Self::NCode => "n",
            Self::UserId => "u",
            Self::Writer => "w",
            Self::Story => "s",
            Self::BigGenre => "bg",
            Self::Genre => "g",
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

impl FromStr for NovelOutput {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "t" => Ok(Self::Title),
            "n" => Ok(Self::NCode),
            "u" => Ok(Self::UserId),
            "w" => Ok(Self::Writer),
            "s" => Ok(Self::Story),
            "bg" => Ok(Self::BigGenre),
            "g" => Ok(Self::Genre),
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

impl Serialize for NovelOutput {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for NovelOutput {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_str(StrVisitor::<Self>::new("novel_output"))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_test::{Token, assert_de_tokens_error, assert_tokens};

    use super::*;
    use crate::utils::serde::dashed_list;

    const VARIANTS: &[(NovelOutput, &str)] = &[
        (NovelOutput::Title, "t"),
        (NovelOutput::NCode, "n"),
        (NovelOutput::UserId, "u"),
        (NovelOutput::Writer, "w"),
        (NovelOutput::Story, "s"),
        (NovelOutput::BigGenre, "bg"),
        (NovelOutput::Genre, "g"),
        (NovelOutput::Keyword, "k"),
        (NovelOutput::Gensaku, "gensaku"),
        (NovelOutput::GeneralFirstUp, "gf"),
        (NovelOutput::GeneralLastUp, "gl"),
        (NovelOutput::NovelType, "nt"),
        (NovelOutput::End, "e"),
        (NovelOutput::GeneralAllNo, "ga"),
        (NovelOutput::Length, "l"),
        (NovelOutput::Time, "ti"),
        (NovelOutput::IsStop, "i"),
        (NovelOutput::IsR15, "ir"),
        (NovelOutput::IsBl, "ibl"),
        (NovelOutput::IsGl, "igl"),
        (NovelOutput::IsZankoku, "izk"),
        (NovelOutput::IsTensei, "its"),
        (NovelOutput::IsTenni, "iti"),
        (NovelOutput::GlobalPoint, "gp"),
        (NovelOutput::DailyPoint, "dp"),
        (NovelOutput::WeeklyPoint, "wp"),
        (NovelOutput::MonthlyPoint, "mp"),
        (NovelOutput::QuarterPoint, "qp"),
        (NovelOutput::YearlyPoint, "yp"),
        (NovelOutput::FavNovelCnt, "f"),
        (NovelOutput::ImpressionCnt, "imp"),
        (NovelOutput::ReviewCnt, "r"),
        (NovelOutput::AllPoint, "a"),
        (NovelOutput::AllHyokaCnt, "ah"),
        (NovelOutput::SasieCnt, "sa"),
        (NovelOutput::Kaiwaritu, "ka"),
        (NovelOutput::NovelUpdatedAt, "nu"),
        (NovelOutput::UpdatedAt, "ua"),
    ];

    #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(default)]
    struct MockRequest {
        #[serde(
            rename = "of",
            skip_serializing_if = "HashSet::is_empty",
            with = "dashed_list"
        )]
        output_format: HashSet<NovelOutput>,
    }

    #[test]
    fn novel_output_ser_de() {
        for &(variant, expected) in VARIANTS {
            assert_tokens(&variant, &[Token::Str(&expected)]);
        }
    }

    #[test]
    fn novel_output_de_invalid() {
        let invalid_strs = ["xx", "z", "123", "foo", "gensak", "uaa", "OF", "IZK"];

        for &invalid in &invalid_strs {
            let expected_msg = format!("invalid output value: {}", invalid);
            assert_de_tokens_error::<NovelOutput>(&[Token::Str(invalid)], &expected_msg);
        }
    }

    #[test]
    fn novel_output_request_ser_de() {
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
