use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone};
use chrono_tz::{Asia::Tokyo, Tz};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use std::convert::TryFrom;
use std::fmt::{self, Display};

use crate::error::NarouError;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum RankingType {
    Day,
    Week,
    Month,
    Quarter,
}

impl Display for RankingType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Day => "d",
            Self::Week => "w",
            Self::Month => "m",
            Self::Quarter => "q",
        };
        write!(f, "{s}")
    }
}

impl TryFrom<&str> for RankingType {
    type Error = NarouError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "d" => Ok(Self::Day),
            "w" => Ok(Self::Week),
            "m" => Ok(Self::Month),
            "q" => Ok(Self::Quarter),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "rankingtype",
                value: value.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct RType {
    pub date: DateTime<Tz>,
    pub ranking_type: RankingType,
}

impl RType {
    const MIN_DATE: NaiveDate = NaiveDate::from_ymd_opt(2013, 5, 1).unwrap();

    /// Creates a new RType, adjusting the date as follows:
    /// - For Week: snaps to the most recent Tuesday (including current day)
    /// - For Month/Quarter: snaps to the 1st of that month
    /// - For Day: no adjustments
    ///
    /// Errors only if the adjusted Asia/Tokyo date would be before 2013-05-01.
    pub fn new<T: TimeZone>(
        date: DateTime<T>,
        ranking_type: RankingType,
    ) -> Result<Self, NarouError> {
        let tokyo_dt = date.with_timezone(&Tokyo);
        let mut naive_date = tokyo_dt.date_naive();

        match ranking_type {
            RankingType::Day => (),
            RankingType::Week => {
                let diff = (naive_date.weekday().num_days_from_monday() + 6) % 7;
                naive_date = naive_date - Duration::days(diff.into());
            }
            RankingType::Month | RankingType::Quarter => {
                naive_date = naive_date
                    .with_day(1)
                    .ok_or(NarouError::DateConversionError("failed to set day to 1"))?;
            }
        }

        if naive_date < Self::MIN_DATE {
            return Err(NarouError::Other(format!(
                "adjusted date {naive_date} before 2013-05-01"
            )));
        }

        let date = Self::from_naive(&naive_date)?;
        Ok(RType { date, ranking_type })
    }

    fn from_naive(naive_date: &NaiveDate) -> Result<DateTime<Tz>, NarouError> {
        Tokyo
            .from_local_datetime(
                &naive_date
                    .and_hms_opt(0, 0, 0)
                    // should be an impossible error case
                    .ok_or_else(|| {
                        NarouError::DateConversionError("failed to clear hour/min/sec")
                    })?,
            )
            .earliest()
            .ok_or_else(|| {
                NarouError::DateConversionError("couldn't adjust date to asia/tokyo due to gap")
            })
    }
}

impl Display for RType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.date.format("%Y%m%d"), self.ranking_type)
    }
}

impl TryFrom<&str> for RType {
    type Error = NarouError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        let s = s.trim();

        let (date, r_type) = s
            .split_once('-')
            .ok_or_else(|| NarouError::DateFormatError {
                recieved: s.to_string(),
                format: "YYYYMMDD-(d/w/m/q)",
            })?;

        let r_type: RankingType = r_type.try_into()?;
        let date =
            NaiveDate::parse_from_str(date, "%Y%m%d").map_err(|_| NarouError::DateFormatError {
                recieved: date.to_string(),
                format: "%Y%m%d",
            })?;

        // parses date twice, but didn't want to copy paste logic
        Self::new(Self::from_naive(&date)?, r_type)
    }
}

impl Serialize for RType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for RType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::try_from(text.as_str()).map_err(|s| de::Error::custom(s))
    }
}
