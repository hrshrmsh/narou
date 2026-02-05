use std::{
    fmt,
    ops::{Bound, RangeBounds},
    str::FromStr,
};

use serde::{Deserialize, Serialize, de, ser};

use crate::{error::NarouError, utils::macros};

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum IntRange {
    Int(u64),
    Range {
        start: Option<u64>,
        end: Option<u64>,
    },
}

impl IntRange {
    pub fn from_bounds<T: RangeBounds<u64>>(bounds: T) -> Self {
        let start = match bounds.start_bound() {
            Bound::Unbounded => None,
            Bound::Included(&v) => Some(v),
            Bound::Excluded(&v) => v.checked_add(1),
        };

        let end = match bounds.end_bound() {
            Bound::Unbounded => None,
            Bound::Included(&v) => Some(v),
            Bound::Excluded(&v) => v.checked_add(1),
        };
        if let Some(s) = start
            && let Some(e) = end
        {
            if s == e {
                return IntRange::Int(s);
            }
        }
        IntRange::Range {
            start: start,
            end: end,
        }
    }

    pub fn is_none(&self) -> bool {
        match self {
            IntRange::Int(_) => false,
            IntRange::Range { start, end } => start.is_none() && end.is_none(),
        }
    }

    pub fn none() -> Self {
        Self::Range {
            start: None,
            end: None,
        }
    }
}

impl From<u64> for IntRange {
    fn from(value: u64) -> Self {
        IntRange::Int(value)
    }
}
macros::cascade_from_unsigned!(IntRange);

impl TryFrom<i64> for IntRange {
    type Error = NarouError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if value < 0 {
            return Err(NarouError::I64ConversionError);
        }
        Ok((value as u64).into())
    }
}
macros::cascade_tryfrom_signed!(IntRange);

impl fmt::Display for IntRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Int(i) => write!(f, "{i}"),
            Self::Range { start, end } => {
                if self.is_none() {
                    return write!(f, "");
                }

                write!(
                    f,
                    "{}-{}",
                    start.map(|i| i.to_string()).unwrap_or("".to_string()),
                    end.map(|i| i.to_string()).unwrap_or("".to_string())
                )
            }
        }
    }
}

impl FromStr for IntRange {
    type Err = NarouError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "" {
            return Ok(Self::none());
        }

        let split_index = s.find('-');
        match split_index {
            Some(index) => {
                let (start, end) = s
                    .split_at_checked(index)
                    // this should never error but checking anyways
                    .ok_or_else(|| NarouError::Other("critical error splitting".to_string()))?;
                let end: &str = &end[1..];

                let start = match start.len() {
                    0 => None,
                    _ => Some(start.parse()?),
                };

                let end = match end.len() {
                    0 => None,
                    _ => Some(end.parse()?),
                };

                if start.is_none() && end.is_none() {
                    return Err(NarouError::IntRangeError("at least one integer must exist"));
                }

                Ok(Self::Range { start, end })
            }
            None => Ok(s.parse::<u64>()?.into()),
        }
    }
}

impl Serialize for IntRange {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        if self.is_none() {
            return serializer.serialize_none();
        }
        match self {
            Self::Int(c) => serializer.serialize_u64(*c),
            Self::Range { .. } => serializer
                .serialize_str(&self.to_string())
                .map_err(ser::Error::custom),
        }
    }
}

struct IntRangeVisitor;

impl<'de> de::Visitor<'de> for IntRangeVisitor {
    type Value = IntRange;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "an integer or an integer range")
    }

    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(v.into())
    }

    fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        v.try_into().map_err(de::Error::custom)
    }

    fn visit_none<E>(self) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(IntRange::none())
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        v.parse().map_err(de::Error::custom)
    }
}

impl<'de> Deserialize<'de> for IntRange {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(IntRangeVisitor)
    }
}

// todo: tests at all!!
