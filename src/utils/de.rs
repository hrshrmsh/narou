use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;

use serde::{Deserialize, de};

use crate::utils::all_count::AllCount;

pub struct StrVisitor<T> {
    _t: PhantomData<T>,
    name: &'static str,
}

impl<T> StrVisitor<T> {
    pub fn new(name: &'static str) -> Self {
        Self {
            _t: PhantomData,
            name,
        }
    }
}

impl<'de, T> de::Visitor<'de> for StrVisitor<T>
where
    T: fmt::Display + FromStr,
    <T as FromStr>::Err: fmt::Display,
{
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "a valid string value for the enum {}", self.name)
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        v.parse().map_err(|e| de::Error::custom(e))
    }
}

pub struct IntEnumVisitor<T> {
    _t: PhantomData<T>,
    valid_values: &'static str,
}

impl<T> IntEnumVisitor<T> {
    pub fn new(valid_values: &'static str) -> Self {
        Self {
            _t: PhantomData,
            valid_values,
        }
    }
}

impl<'de, T> de::Visitor<'de> for IntEnumVisitor<T>
where
    T: TryFrom<u64> + TryFrom<i64> + FromStr,
    <T as TryFrom<u64>>::Error: fmt::Display,
    <T as TryFrom<i64>>::Error: fmt::Display,
    <T as FromStr>::Err: fmt::Display,
{
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(
            formatter,
            "an integer or integer-parseable string from the following: [{}]",
            self.valid_values
        )
    }

    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        T::try_from(v).map_err(de::Error::custom)
    }

    fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        T::try_from(v).map_err(de::Error::custom)
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        v.parse().map_err(de::Error::custom)
    }
}

pub struct AllCountVisitor<C, I> {
    _c: PhantomData<C>,
    _i: PhantomData<I>,
}

impl<C, I> AllCountVisitor<C, I> {
    pub fn new() -> Self {
        Self {
            _c: PhantomData,
            _i: PhantomData,
        }
    }
}

impl<'de, C, I> de::Visitor<'de> for AllCountVisitor<C, I>
where
    C: From<(u64, Vec<I>)>,
    I: Deserialize<'de>,
{
    type Value = C;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(
            formatter,
            "a sequence starting with an integer allcount followed by search results"
        )
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: de::SeqAccess<'de>,
    {
        let all_count: AllCount = seq
            .next_element()?
            .ok_or_else(|| de::Error::custom("an allcount element for first index"))?;
        let len = all_count.all_count;

        let mut results = (len, Vec::new());

        if len > 0 {
            while let Some(result) = seq.next_element::<I>()? {
                results.1.push(result);
            }
        }

        Ok(results.into())
    }
}

#[cfg(test)]
mod tests {
    use serde::Serialize;
    use serde_test::{Token, assert_de_tokens, assert_tokens};

    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
    #[serde(into = "u64")]
    enum MockIntEnum {
        Zero,
    }

    impl From<MockIntEnum> for u64 {
        fn from(_: MockIntEnum) -> Self {
            0
        }
    }

    impl TryFrom<u64> for MockIntEnum {
        type Error = String;

        fn try_from(value: u64) -> Result<Self, Self::Error> {
            match value {
                0 => Ok(Self::Zero),
                _ => Err(String::new()),
            }
        }
    }

    impl TryFrom<i64> for MockIntEnum {
        type Error = String;

        fn try_from(value: i64) -> Result<Self, Self::Error> {
            Self::try_from(value as u64)
        }
    }

    impl FromStr for MockIntEnum {
        type Err = String;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            match s {
                "0" => Ok(Self::Zero),
                _ => Err(String::new()),
            }
        }
    }

    impl<'de> Deserialize<'de> for MockIntEnum {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            deserializer.deserialize_any(IntEnumVisitor::<Self>::new("0, 1"))
        }
    }

    #[test]
    fn test_ser_de() {
        assert_tokens(&MockIntEnum::Zero, &[Token::U64(0)]);
    }

    #[test]
    fn test_de_str() {
        assert_de_tokens(&MockIntEnum::Zero, &[Token::Str("0")]);
        assert_de_tokens(&MockIntEnum::Zero, &[Token::Char('0')]);
        assert_de_tokens(&MockIntEnum::Zero, &[Token::BorrowedStr("0")]);
        assert_de_tokens(&MockIntEnum::Zero, &[Token::String("0")]);
    }

    #[test]
    fn test_de_unsigned_ints() {
        assert_de_tokens(&MockIntEnum::Zero, &[Token::U32(0)]);
        assert_de_tokens(&MockIntEnum::Zero, &[Token::U16(0)]);
        assert_de_tokens(&MockIntEnum::Zero, &[Token::U8(0)]);
    }

    #[test]
    fn test_de_signed_ints() {
        assert_de_tokens(&MockIntEnum::Zero, &[Token::I64(0)]);
        assert_de_tokens(&MockIntEnum::Zero, &[Token::I32(0)]);
        assert_de_tokens(&MockIntEnum::Zero, &[Token::I16(0)]);
        assert_de_tokens(&MockIntEnum::Zero, &[Token::I8(0)]);
    }
}
