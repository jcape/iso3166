//! Serialization support for our types.

#[cfg(feature = "alloc")]
extern crate alloc;

use crate::{Alpha2, Alpha3, Numeric};
use core::{
    fmt::{Display, Formatter, Result as FmtResult},
    marker::PhantomData,
    str::FromStr,
};
use serde::{
    Deserialize, Serialize,
    de::{Error, Visitor},
};

#[cfg(feature = "alloc")]
use alloc::string::String;

#[cfg(feature = "serde")]
impl Serialize for Alpha2 {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Alpha2 {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_str(StrVisitor::<Self>::new("An ISO 3166-1 alpha-2 string code"))
    }
}

#[cfg(feature = "serde")]
impl Serialize for Alpha3 {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Alpha3 {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_str(StrVisitor::<Self>::new("An ISO 3166-1 alpha-3 string code"))
    }
}

#[cfg(feature = "serde")]
impl Serialize for Numeric {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_u16(*self as u16)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Numeric {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_u16(NumericVisitor)
    }
}

/// A serde deserialization visitor.
struct NumericVisitor;

impl Visitor<'_> for NumericVisitor {
    type Value = Numeric;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str("An ISO3166 numeric code")
    }

    fn visit_i128<E>(self, v: i128) -> Result<Self::Value, E>
    where
        E: Error,
    {
        let value = u16::try_from(v).map_err(E::custom)?;
        Numeric::from_u16(value).map_err(E::custom)
    }

    fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
    where
        E: Error,
    {
        let value = u16::try_from(v).map_err(E::custom)?;
        Numeric::from_u16(value).map_err(E::custom)
    }

    fn visit_i32<E>(self, v: i32) -> Result<Self::Value, E>
    where
        E: Error,
    {
        let value = u16::try_from(v).map_err(E::custom)?;
        Numeric::from_u16(value).map_err(E::custom)
    }

    fn visit_i16<E>(self, v: i16) -> Result<Self::Value, E>
    where
        E: Error,
    {
        let value = u16::try_from(v).map_err(E::custom)?;
        Numeric::from_u16(value).map_err(E::custom)
    }

    fn visit_u128<E>(self, v: u128) -> Result<Self::Value, E>
    where
        E: Error,
    {
        let value = u16::try_from(v).map_err(E::custom)?;
        Numeric::from_u16(value).map_err(E::custom)
    }

    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
    where
        E: Error,
    {
        let value = u16::try_from(v).map_err(E::custom)?;
        Numeric::from_u16(value).map_err(E::custom)
    }

    fn visit_u32<E>(self, v: u32) -> Result<Self::Value, E>
    where
        E: Error,
    {
        let value = u16::try_from(v).map_err(E::custom)?;
        Numeric::from_u16(value).map_err(E::custom)
    }

    fn visit_u16<E>(self, v: u16) -> Result<Self::Value, E>
    where
        E: Error,
    {
        Numeric::from_u16(v).map_err(E::custom)
    }
}

/// A generic string visitor.
struct StrVisitor<T> {
    /// The description of the expected input, used in error messages.
    expecting: &'static str,
    /// Consuming the type.
    _phantom: PhantomData<T>,
}

impl<T> StrVisitor<T> {
    /// Create a new visitor which describes its expected input as `expecting`.
    const fn new(expecting: &'static str) -> Self {
        Self {
            expecting,
            _phantom: PhantomData,
        }
    }
}

impl<'de, T> Visitor<'de> for StrVisitor<T>
where
    T: FromStr,
    T::Err: Display,
{
    type Value = T;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str(self.expecting)
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: Error,
    {
        Self::Value::from_str(v).map_err(|err| E::custom(err))
    }

    #[cfg(feature = "alloc")]
    fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
    where
        E: Error,
    {
        Self::Value::from_str(&v).map_err(|err| E::custom(err))
    }

    fn visit_borrowed_str<E>(self, v: &'de str) -> Result<Self::Value, E>
    where
        E: Error,
    {
        Self::Value::from_str(v).map_err(|err| E::custom(err))
    }
}

#[cfg(test)]
mod test {
    extern crate std;

    use crate::{Alpha2, Alpha3, Numeric};
    use core::fmt::Debug;
    use serde::{
        Deserialize,
        de::{
            IntoDeserializer,
            value::{BorrowedStrDeserializer, Error as DeError},
        },
    };

    use std::string::{String, ToString};

    const NUMERIC: Numeric = Numeric::UnitedStatesOfAmerica;
    const NUMERIC_JSON: &str = "840";

    const ALPHA2: Alpha2 = Alpha2::UnitedStatesOfAmerica;
    const ALPHA2_JSON: &str = "\"US\"";

    const ALPHA3: Alpha3 = Alpha3::UnitedStatesOfAmerica;
    const ALPHA3_JSON: &str = "\"USA\"";

    #[test]
    fn numeric() {
        let json = serde_json::to_string(&NUMERIC).expect("numeric serialization");
        assert_eq!(NUMERIC_JSON, json);

        let actual = serde_json::from_str::<Numeric>(&json).expect("numeric deserialization");
        assert_eq!(NUMERIC, actual);
    }

    #[test]
    fn alpha2() {
        let json = serde_json::to_string(&ALPHA2).expect("alpha2 serialization");
        assert_eq!(ALPHA2_JSON, json);

        let actual = serde_json::from_str::<Alpha2>(&json).expect("alpha2 deserialization");
        assert_eq!(ALPHA2, actual);
    }

    #[test]
    fn alpha3() {
        let json = serde_json::to_string(&ALPHA3).expect("alpha2 serialization");
        assert_eq!(ALPHA3_JSON, json);

        let actual = serde_json::from_str::<Alpha3>(&json).expect("alpha2 deserialization");
        assert_eq!(ALPHA3, actual);
    }

    /// Deserialize a [`Numeric`] from anything that can become a deserializer.
    fn numeric_from<T>(value: T) -> Result<Numeric, DeError>
    where
        T: IntoDeserializer<'static, DeError>,
    {
        Numeric::deserialize(value.into_deserializer())
    }

    #[yare::parameterized(
        i16_ok = {numeric_from(840_i16), Ok(NUMERIC)},
        i16_negative = {numeric_from(-1_i16), Err("fit in target type")},
        i16_unknown = {numeric_from(123_i16), Err("Unknown Code")},
        i32_ok = {numeric_from(840_i32), Ok(NUMERIC)},
        i32_negative = {numeric_from(-1_i32), Err("fit in target type")},
        i32_unknown = {numeric_from(123_i32), Err("Unknown Code")},
        i64_ok = {numeric_from(840_i64), Ok(NUMERIC)},
        i64_negative = {numeric_from(-1_i64), Err("fit in target type")},
        i64_unknown = {numeric_from(123_i64), Err("Unknown Code")},
        i128_ok = {numeric_from(840_i128), Ok(NUMERIC)},
        i128_negative = {numeric_from(-1_i128), Err("fit in target type")},
        i128_unknown = {numeric_from(123_i128), Err("Unknown Code")},
        u16_ok = {numeric_from(840_u16), Ok(NUMERIC)},
        u16_unknown = {numeric_from(123_u16), Err("Unknown Code")},
        u32_ok = {numeric_from(840_u32), Ok(NUMERIC)},
        u32_too_big = {numeric_from(u32::MAX), Err("fit in target type")},
        u32_unknown = {numeric_from(123_u32), Err("Unknown Code")},
        u64_ok = {numeric_from(840_u64), Ok(NUMERIC)},
        u64_too_big = {numeric_from(u64::MAX), Err("fit in target type")},
        u64_unknown = {numeric_from(123_u64), Err("Unknown Code")},
        u128_ok = {numeric_from(840_u128), Ok(NUMERIC)},
        u128_too_big = {numeric_from(u128::MAX), Err("fit in target type")},
        u128_unknown = {numeric_from(123_u128), Err("Unknown Code")},
        user_assigned = {numeric_from(900_u16), Ok(Numeric::User900)},
        wrong_type = {numeric_from(true), Err("An ISO3166 numeric code")},
    )]
    fn numeric_visitor(actual: Result<Numeric, DeError>, expected: Result<Numeric, &str>) {
        check(actual, expected);
    }

    /// Compare a deserialization result against an expected value or error substring.
    fn check<T>(actual: Result<T, DeError>, expected: Result<T, &str>)
    where
        T: Debug + PartialEq,
    {
        match (actual, expected) {
            (Ok(actual), Ok(expected)) => assert_eq!(expected, actual),
            (Err(err), Err(needle)) => {
                let msg = err.to_string();
                assert!(msg.contains(needle), "{msg:?} does not contain {needle:?}");
            }
            (actual, expected) => panic!("expected {expected:?}, got {actual:?}"),
        }
    }

    #[yare::parameterized(
        ok = {"US", Ok(ALPHA2)},
        unknown = {"QB", Err("Unknown Code")},
        length = {"USA", Err("Invalid Length")},
    )]
    fn alpha2_visitor(input: &'static str, expected: Result<Alpha2, &str>) {
        check(Alpha2::deserialize(input.into_deserializer()), expected);
        check(
            Alpha2::deserialize(BorrowedStrDeserializer::<DeError>::new(input)),
            expected,
        );
        check(
            Alpha2::deserialize(String::from(input).into_deserializer()),
            expected,
        );
    }

    #[yare::parameterized(
        ok = {"USA", Ok(ALPHA3)},
        unknown = {"BBB", Err("Unknown Code")},
        length = {"USAID", Err("Invalid Length")},
    )]
    fn alpha3_visitor(input: &'static str, expected: Result<Alpha3, &str>) {
        check(Alpha3::deserialize(input.into_deserializer()), expected);
        check(
            Alpha3::deserialize(BorrowedStrDeserializer::<DeError>::new(input)),
            expected,
        );
        check(
            Alpha3::deserialize(String::from(input).into_deserializer()),
            expected,
        );
    }

    #[test]
    fn str_visitor_wrong_type() {
        check::<Alpha2>(
            Alpha2::deserialize(840_u16.into_deserializer()),
            Err("An ISO 3166-1 alpha-2 string code"),
        );
        check::<Alpha3>(
            Alpha3::deserialize(840_u16.into_deserializer()),
            Err("An ISO 3166-1 alpha-3 string code"),
        );
    }
}
