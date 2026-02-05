use serde::{Deserialize, Serialize};

use std::{fmt, str::FromStr};

use crate::{error::NarouError, utils::de::StrVisitor};

/// Order parameters
#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum NovelOrder {
    /// New updates first
    New,
    /// Descending by bookmark count
    FavoriteNovelCount,
    /// Descending by review count
    ReviewCount,
    /// Descending by overall points
    HyokaDesc,
    /// Ascending by overall points
    HyokaAsc,
    /// Descending by daily points
    DailyPoint,
    /// Descending by weekly points
    WeeklyPoint,
    /// Descending by monthly points
    MonthlyPoint,
    /// Descending by quarterly points
    QuarterPoint,
    /// Descending by yearly points
    YearlyPoint,
    /// Descending by impression count
    ImpressionCount,
    /// Descending by number of raters
    HyokaCountDesc,
    /// Ascending by number of raters
    HyokaCountAsc,
    /// Descending by weekly unique users
    Weekly,
    /// Descending by novel length
    LengthDesc,
    /// Ascending by novel length
    LengthAsc,
    /// First publication order
    GeneralFirstUp,
    /// Ascending by N-code (oldest first)
    NCodeAsc,
    /// Descending by N-code (newest first)
    NCodeDesc,
    /// Oldest first
    Old,
}

impl fmt::Display for NovelOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::New => "new",
            Self::FavoriteNovelCount => "favnovelcnt",
            Self::ReviewCount => "reviewcnt",
            Self::HyokaDesc => "hyoka",
            Self::HyokaAsc => "hyokaasc",
            Self::DailyPoint => "dailypoint",
            Self::WeeklyPoint => "weeklypoint",
            Self::MonthlyPoint => "monthlypoint",
            Self::QuarterPoint => "quarterpoint",
            Self::YearlyPoint => "yearlypoint",
            Self::ImpressionCount => "impressioncnt",
            Self::HyokaCountDesc => "hyokacnt",
            Self::HyokaCountAsc => "hyokacntasc",
            Self::Weekly => "weekly",
            Self::LengthDesc => "lengthdesc",
            Self::LengthAsc => "lengthasc",
            Self::GeneralFirstUp => "generalfirstup",
            Self::NCodeAsc => "ncodeasc",
            Self::NCodeDesc => "ncodedesc",
            Self::Old => "old",
        };
        write!(f, "{s}")
    }
}

impl FromStr for NovelOrder {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "new" => Ok(Self::New),
            "favnovelcnt" => Ok(Self::FavoriteNovelCount),
            "reviewcnt" => Ok(Self::ReviewCount),
            "hyoka" => Ok(Self::HyokaDesc),
            "hyokaasc" => Ok(Self::HyokaAsc),
            "dailypoint" => Ok(Self::DailyPoint),
            "weeklypoint" => Ok(Self::WeeklyPoint),
            "monthlypoint" => Ok(Self::MonthlyPoint),
            "quarterpoint" => Ok(Self::QuarterPoint),
            "yearlypoint" => Ok(Self::YearlyPoint),
            "impressioncnt" => Ok(Self::ImpressionCount),
            "hyokacnt" => Ok(Self::HyokaCountDesc),
            "hyokacntasc" => Ok(Self::HyokaCountAsc),
            "weekly" => Ok(Self::Weekly),
            "lengthdesc" => Ok(Self::LengthDesc),
            "lengthasc" => Ok(Self::LengthAsc),
            "generalfirstup" => Ok(Self::GeneralFirstUp),
            "ncodeasc" => Ok(Self::NCodeAsc),
            "ncodedesc" => Ok(Self::NCodeDesc),
            "old" => Ok(Self::Old),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "novel_order",
                value: s.to_string(),
            }),
        }
    }
}

impl Serialize for NovelOrder {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for NovelOrder {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_str(StrVisitor::<Self>::new("order"))
    }
}

#[cfg(test)]
mod tests {
    use serde_test::{Token, assert_de_tokens_error, assert_tokens};

    use super::*;

    const VARIANTS: &[(NovelOrder, &str)] = &[
        (NovelOrder::New, "new"),
        (NovelOrder::FavoriteNovelCount, "favnovelcnt"),
        (NovelOrder::ReviewCount, "reviewcnt"),
        (NovelOrder::HyokaDesc, "hyoka"),
        (NovelOrder::HyokaAsc, "hyokaasc"),
        (NovelOrder::DailyPoint, "dailypoint"),
        (NovelOrder::WeeklyPoint, "weeklypoint"),
        (NovelOrder::MonthlyPoint, "monthlypoint"),
        (NovelOrder::QuarterPoint, "quarterpoint"),
        (NovelOrder::YearlyPoint, "yearlypoint"),
        (NovelOrder::ImpressionCount, "impressioncnt"),
        (NovelOrder::HyokaCountDesc, "hyokacnt"),
        (NovelOrder::HyokaCountAsc, "hyokacntasc"),
        (NovelOrder::Weekly, "weekly"),
        (NovelOrder::LengthDesc, "lengthdesc"),
        (NovelOrder::LengthAsc, "lengthasc"),
        (NovelOrder::GeneralFirstUp, "generalfirstup"),
        (NovelOrder::NCodeAsc, "ncodeasc"),
        (NovelOrder::NCodeDesc, "ncodedesc"),
        (NovelOrder::Old, "old"),
    ];

    #[test]
    fn order_ser_de() {
        for &(variant, expected) in VARIANTS {
            assert_tokens(&variant, &[Token::Str(&expected)]);
        }
    }

    #[test]
    fn order_de_invalid() {
        let invalid_strs = [
            "xx",
            "z",
            "123",
            "foo",
            "length",
            "hyokadesc",
            "oldd",
            "NEW",
        ];

        for &invalid in &invalid_strs {
            let expected_msg = format!("invalid novel_order value: {}", invalid);
            assert_de_tokens_error::<NovelOrder>(&[Token::Str(invalid)], &expected_msg);
        }
    }
}
