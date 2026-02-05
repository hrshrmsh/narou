use std::{fmt, str::FromStr};

use chrono::{DateTime, TimeZone, Utc};
use chrono_tz::{Asia::Tokyo, Tz};
use serde::{Deserialize, Serialize, de, ser};

use crate::{error::NarouError, utils::macros};

#[derive(Clone, Debug, Hash, Eq, PartialEq)]
pub enum DateRange {
    Choice(DateChoice),
    Time(DateTime<Tz>),
    Range {
        start: Option<DateTime<Tz>>,
        end: Option<DateTime<Tz>>,
    },
}

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DateChoice {
    ThisWeek,
    LastWeek,
    SevenDay,
    ThisMonth,
    LastMonth,
}

impl FromStr for DateChoice {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "thisweek" => Ok(Self::ThisWeek),
            "lastweek" => Ok(Self::LastWeek),
            "sevenday" => Ok(Self::SevenDay),
            "thismonth" => Ok(Self::ThisMonth),
            "lastmonth" => Ok(Self::LastMonth),
            _ => Err(NarouError::InvalidEnumValue {
                enum_name: "datechoice",
                value: s.to_string(),
            }),
        }
    }
}

impl fmt::Display for DateChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ThisWeek => "thisweek",
            Self::LastWeek => "lastweek",
            Self::SevenDay => "sevenday",
            Self::ThisMonth => "thismonth",
            Self::LastMonth => "lastmonth",
        };
        write!(f, "{s}")
    }
}

impl DateRange {
    pub fn is_none(&self) -> bool {
        match self {
            Self::Range { start, end } => start.is_none() && end.is_none(),
            _ => false,
        }
    }

    fn to_tokyo(timestamp: i64) -> Result<DateTime<Tz>, NarouError> {
        Ok(Utc
            .timestamp_opt(timestamp, 0)
            .single()
            .ok_or_else(|| NarouError::DateRangeError("timestamp not valid"))?
            .with_timezone(&Tokyo))
    }

    fn parse_timestamp(timestamp: &str) -> Result<Option<i64>, NarouError> {
        if timestamp.is_empty() {
            Ok(None)
        } else {
            let v = timestamp
                .parse::<i64>()
                .map_err(|e| NarouError::ParseIntError(e))?;
            if v >= 0 {
                Ok(Some(v))
            } else {
                Err(NarouError::DateRangeError(
                    "negative timestamps not supported",
                ))
            }
        }
    }
}

impl fmt::Display for DateRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DateRange::Choice(choice) => choice.fmt(f),
            DateRange::Time(dt) => write!(f, "{}", dt.timestamp()),
            DateRange::Range { start, end } => {
                if *start == None && *end == None {
                    return Ok(());
                }
                if let Some(s) = start {
                    write!(f, "{}", s.timestamp())?;
                }
                write!(f, "-")?;
                if let Some(e) = end {
                    write!(f, "{}", e.timestamp())?;
                }
                Ok(())
            }
        }
    }
}

impl TryFrom<i64> for DateRange {
    type Error = NarouError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value < 0 {
            return Err(NarouError::DateRangeError(
                "negative timestamps not supported",
            ));
        }
        Ok(DateRange::Time(Self::to_tokyo(value)?))
    }
}
macros::cascade_tryfrom_signed!(DateRange);

impl TryFrom<u64> for DateRange {
    type Error = NarouError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        i64::try_from(value)
            .map_err(|_| NarouError::I64ConversionError)?
            .try_into()
    }
}
macros::cascade_tryfrom_unsigned!(DateRange);

impl FromStr for DateRange {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok(choice) = s.parse() {
            return Ok(DateRange::Choice(choice));
        }

        let split_index = s.find('-');
        match split_index {
            Some(index) => {
                let (start, end) = s
                    .split_at_checked(index)
                    // this should never error but checking anyways
                    .ok_or_else(|| NarouError::Other("critical error splitting".to_string()))?;
                let end = &end[1..];

                let start = Self::parse_timestamp(start)?
                    .map(|timestamp| Self::to_tokyo(timestamp))
                    .transpose()?;
                let end = Self::parse_timestamp(end)?
                    .map(|timestamp| Self::to_tokyo(timestamp))
                    .transpose()?;

                if start.is_none() && end.is_none() {
                    return Err(NarouError::DateRangeError(
                        "can't create date range with no timestamps",
                    ));
                }

                Ok(DateRange::Range { start, end })
            }
            None => {
                let ts = Self::parse_timestamp(s)?
                    .ok_or_else(|| NarouError::DateRangeError("timestamp cannot be empty"))?;
                if ts < 0 {
                    return Err(NarouError::DateRangeError(
                        "negative timestamps not allowed",
                    ));
                }
                Ok(Self::Time(Self::to_tokyo(ts)?))
            }
        }
    }
}

impl Serialize for DateRange {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            Self::Choice(choice) => choice.serialize(serializer),
            Self::Time(dt) => serializer.serialize_i64(dt.timestamp()),
            Self::Range { start: _, end: _ } => {
                if self.is_none() {
                    return Err(ser::Error::custom("at least one timestamp"));
                }
                serializer.serialize_str(&self.to_string())
            }
        }
    }
}

struct DateRangeVisitor;

impl<'de> de::Visitor<'de> for DateRangeVisitor {
    type Value = DateRange;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "a date choice or a timestamp range")
    }

    fn visit_str<E>(self, s: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        DateRange::from_str(s).map_err(|e| de::Error::custom(e))
    }

    fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(v.try_into().map_err(|e| E::custom(e))?)
    }

    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(v.try_into().map_err(|e| E::custom(e))?)
    }
}

impl<'de> Deserialize<'de> for DateRange {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(DateRangeVisitor)
    }
}

// todo: unit test w/ serde_test
#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use serde_json::{Value, from_str, from_value, to_string, to_value};

    fn dt(ts: i64) -> DateTime<Tz> {
        Utc.timestamp_opt(ts, 0)
            .single()
            .unwrap()
            .with_timezone(&Tokyo)
    }

    #[test]
    fn choice_thisweek() {
        let orig = DateRange::Choice(DateChoice::ThisWeek);
        let json = to_string(&orig).unwrap();
        assert_eq!(json, "\"thisweek\"");
        let de: DateRange = from_str(&json).unwrap();
        assert_eq!(de, orig);
    }

    #[test]
    fn single_time_number_roundtrip() {
        let ts = 1767744000; // 2026-01-07 00:00 UTC
        let orig = DateRange::Time(dt(ts));
        let val: Value = to_value(&orig).unwrap();
        assert!(val.is_number());
        assert_eq!(val.as_i64().unwrap(), ts);
        let de: DateRange = from_value(val).unwrap();
        assert_eq!(de, orig);
    }

    #[test]
    fn single_time_str_roundtrip() {
        let ts = 1767744000;
        let orig = DateRange::Time(dt(ts));
        let json = format!("\"{ts}\"");
        let de: DateRange = from_str(&json).unwrap();
        assert_eq!(de, orig);
    }

    #[test]
    fn range_full() {
        let start_ts = 1767744000;
        let end_ts = 1767830400; // +1 day
        let orig = DateRange::Range {
            start: Some(dt(start_ts)),
            end: Some(dt(end_ts)),
        };
        let json = to_string(&orig).unwrap();
        assert_eq!(json, format!("\"{start_ts}-{end_ts}\""));
        let de: DateRange = from_str(&json).unwrap();
        assert_eq!(de, orig);
    }

    #[test]
    fn range_start_only() {
        let ts = 1767744000;
        let orig = DateRange::Range {
            start: Some(dt(ts)),
            end: None,
        };
        let json = to_string(&orig).unwrap();
        assert_eq!(json, format!("\"{ts}-\""));
        let de: DateRange = from_str(&json).unwrap();
        assert_eq!(de, orig);
    }

    #[test]
    fn range_end_only() {
        let ts = 1767744000;
        let orig = DateRange::Range {
            start: None,
            end: Some(dt(ts)),
        };
        let json = to_string(&orig).unwrap();
        assert_eq!(json, format!("\"-{ts}\""));
        let de: DateRange = from_str(&json).unwrap();
        assert_eq!(de, orig);
    }

    #[test]
    #[should_panic(expected = "at least one timestamp")]
    fn serialize_both_none_panics() {
        let orig = DateRange::Range {
            start: None,
            end: None,
        };
        let _ = to_string(&orig).unwrap(); // should err
    }

    #[test]
    fn deserialize_both_none_errors() {
        let json = "\"-\"";
        assert!(from_str::<DateRange>(json).is_err());
    }

    #[test]
    fn negative_single_number_errors() {
        let val = Value::Number((-123i64).into());
        assert!(from_value::<DateRange>(val).is_err());
    }

    #[test]
    fn negative_in_range_errors() {
        let json = "\"-123-456\"";
        assert!(from_str::<DateRange>(json).is_err());
        let json2 = "\"123--456\"";
        assert!(from_str::<DateRange>(json2).is_err());
    }

    #[test]
    fn invalid_garbage_errors() {
        let json = "\"blahblah\"";
        assert!(from_str::<DateRange>(json).is_err());
    }
}
