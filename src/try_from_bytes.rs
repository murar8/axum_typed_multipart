use crate::str_to_bool::str_to_bool;
use anyhow::Context as _;
use axum::body::Bytes;
use std::str::FromStr;

#[expect(clippy::redundant_pub_crate, reason = "`pub` trips `unnameable_types`")]
pub(crate) trait TryFromBytes: Sized {
    /// Create the supplied type from the field data.
    fn try_from_bytes(bytes: Bytes) -> Result<Self, anyhow::Error>;
}

impl TryFromBytes for String {
    fn try_from_bytes(bytes: Bytes) -> Result<Self, anyhow::Error> {
        let value = Self::from_utf8(bytes.into())?;
        Ok(value)
    }
}

impl TryFromBytes for bool {
    fn try_from_bytes(bytes: Bytes) -> Result<Self, anyhow::Error> {
        let text = std::str::from_utf8(&bytes)?;
        str_to_bool(text).context("Invalid boolean value")
    }
}

/// Parse the UTF-8 text of the field data using [`FromStr`].
fn parse_utf8<T: FromStr<Err: Into<anyhow::Error>>>(bytes: &[u8]) -> Result<T, anyhow::Error> {
    let text = std::str::from_utf8(bytes)?;
    text.parse().map_err(Into::into)
}

/// Generate [`TryFromBytes`] implementations for the supplied data types using
/// [`parse_utf8`].
macro_rules! gen_try_from_bytes_impl {
    ( $($type: ty),* ) => {
        $(
            impl TryFromBytes for $type {
                fn try_from_bytes(bytes: Bytes) -> Result<Self, anyhow::Error> {
                    parse_utf8(&bytes)
                }
            }
        )*
    };
}

gen_try_from_bytes_impl!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, char
);
#[cfg(feature = "chrono_0_4")]
gen_try_from_bytes_impl!(chrono_0_4::NaiveDate);
#[cfg(feature = "jiff_1")]
gen_try_from_bytes_impl!(
    jiff_1::civil::Date,
    jiff_1::civil::Time,
    jiff_1::civil::DateTime,
    jiff_1::civil::ISOWeekDate,
    jiff_1::Timestamp,
    jiff_1::ZonedDateTime,
    jiff_1::Span,
    jiff_1::SignedDuration
);
#[cfg(feature = "rust_decimal_1")]
gen_try_from_bytes_impl!(rust_decimal_1::Decimal);
#[cfg(feature = "uuid_1")]
gen_try_from_bytes_impl!(uuid_1::Uuid);

#[cfg(feature = "chrono_0_4")]
impl<Tz> TryFromBytes for chrono_0_4::DateTime<Tz>
where
    Tz: chrono_0_4::TimeZone,
    Self: FromStr<Err: Into<anyhow::Error>>,
{
    fn try_from_bytes(bytes: Bytes) -> Result<Self, anyhow::Error> {
        parse_utf8(&bytes)
    }
}

#[cfg(test)]
#[cfg_attr(all(coverage_nightly, test), coverage(off))]
mod tests {
    use super::*;
    use std::fmt::Debug;

    #[track_caller]
    fn test_valid<T>(input: impl Into<Bytes>, expected: impl Into<T>)
    where
        T: TryFromBytes + PartialEq + Debug,
    {
        assert_eq!(T::try_from_bytes(input.into()).unwrap(), expected.into());
    }

    #[track_caller]
    fn test_invalid<T: TryFromBytes + Debug>(input: impl Into<Bytes>) {
        T::try_from_bytes(input.into()).unwrap_err();
    }

    #[test]
    fn try_from_bytes_string() {
        test_valid::<String>("asd", "asd");
        test_invalid::<String>(Bytes::from(vec![0x80]));
    }

    #[test]
    fn try_from_bytes_i8() {
        test_valid::<i8>("-42", -42);
        test_invalid::<i8>("invalid");
    }

    #[test]
    fn try_from_bytes_i16() {
        test_valid::<i16>("-42", -42i16);
        test_invalid::<i16>("invalid");
    }

    #[test]
    fn try_from_bytes_i32() {
        test_valid::<i32>("-42", -42);
        test_invalid::<i32>("invalid");
    }

    #[test]
    fn try_from_bytes_i64() {
        test_valid::<i64>("-42", -42);
        test_invalid::<i64>("invalid");
    }

    #[test]
    fn try_from_bytes_i128() {
        test_valid::<i128>("-42", -42);
        test_invalid::<i128>("invalid");
    }

    #[test]
    fn try_from_bytes_isize() {
        test_valid::<isize>("-42", -42isize);
        test_invalid::<isize>("invalid");
    }

    #[test]
    fn try_from_bytes_u8() {
        test_valid::<u8>("42", 42);
        test_invalid::<u8>("invalid");
    }

    #[test]
    fn try_from_bytes_u16() {
        test_valid::<u16>("42", 42u16);
        test_invalid::<u16>("invalid");
    }

    #[test]
    fn try_from_bytes_u32() {
        test_valid::<u32>("42", 42u32);
        test_invalid::<u32>("invalid");
    }

    #[test]
    fn try_from_bytes_u64() {
        test_valid::<u64>("42", 42u64);
        test_invalid::<u64>("invalid");
    }

    #[test]
    fn try_from_bytes_u128() {
        test_valid::<u128>("42", 42u128);
        test_invalid::<u128>("invalid");
    }

    #[test]
    fn try_from_bytes_usize() {
        test_valid::<usize>("42", 42usize);
        test_invalid::<usize>("invalid");
    }

    #[test]
    fn try_from_bytes_f32() {
        test_valid::<f32>("42.0", 42.0f32);
        test_invalid::<f32>("invalid");
    }

    #[test]
    fn try_from_bytes_f64() {
        test_valid::<f64>("42.0", 42.0);
        test_invalid::<f64>("invalid");
    }

    #[test]
    fn try_from_bytes_bool() {
        test_valid::<bool>("true", true);
        test_valid::<bool>("false", false);
        test_invalid::<bool>("invalid");
        test_invalid::<bool>(Bytes::from_static(&[0x80]));
    }

    #[test]
    fn try_from_bytes_char() {
        test_valid::<char>("a", 'a');
        test_invalid::<char>("invalid");
        test_invalid::<char>(Bytes::from_static(&[0x80]));
    }

    #[cfg(feature = "chrono_0_4")]
    #[test]
    fn try_from_bytes_chrono_naive_date() {
        use chrono_0_4::NaiveDate;
        test_valid::<NaiveDate>("2024-01-01", NaiveDate::from_ymd_opt(2024, 1, 1).unwrap());
        test_invalid::<NaiveDate>("invalid");
        test_invalid::<NaiveDate>(Bytes::from_static(&[0x80]));
    }

    #[cfg(feature = "jiff_1")]
    #[test]
    fn try_from_bytes_jiff_date() {
        use jiff_1::civil::{Date, date};
        test_valid::<Date>("2024-01-01", date(2024, 1, 1));
        test_invalid::<Date>("invalid");
        test_invalid::<Date>(Bytes::from_static(&[0x80]));
    }

    #[cfg(feature = "jiff_1")]
    #[test]
    fn try_from_bytes_jiff_time() {
        use jiff_1::civil::{Time, time};
        test_valid::<Time>("04:20:00", time(4, 20, 0, 0));
        test_invalid::<Time>("invalid");
    }

    #[cfg(feature = "jiff_1")]
    #[test]
    fn try_from_bytes_jiff_datetime() {
        use jiff_1::civil::{DateTime, date};
        test_valid::<DateTime>("2024-01-01T04:20:00", date(2024, 1, 1).at(4, 20, 0, 0));
        test_invalid::<DateTime>("invalid");
    }

    #[cfg(feature = "jiff_1")]
    #[test]
    fn try_from_bytes_jiff_iso_week_date() {
        use jiff_1::civil::{ISOWeekDate, Weekday};
        let expected = ISOWeekDate::new(2024, 1, Weekday::Monday).unwrap();
        test_valid::<ISOWeekDate>("2024-W01-1", expected);
        test_invalid::<ISOWeekDate>("invalid");
    }

    #[cfg(feature = "jiff_1")]
    #[test]
    fn try_from_bytes_jiff_timestamp() {
        use jiff_1::Timestamp;
        test_valid::<Timestamp>("2024-01-01T04:20:00Z", Timestamp::constant(1_704_082_800, 0));
        test_invalid::<Timestamp>("invalid");
    }

    #[cfg(feature = "jiff_1")]
    #[test]
    fn try_from_bytes_jiff_zoned_datetime() {
        use jiff_1::ZonedDateTime;
        use jiff_1::civil::date;
        use jiff_1::tz::{Offset, TimeZone};
        let tz = TimeZone::fixed(Offset::constant(1));
        let expected = date(2024, 1, 1).at(4, 20, 0, 0).to_zoned_datetime(tz).unwrap();
        test_valid::<ZonedDateTime>("2024-01-01T04:20:00+01:00[+01:00]", expected);
        test_invalid::<ZonedDateTime>("invalid");
    }

    #[cfg(feature = "jiff_1")]
    #[test]
    fn try_from_bytes_jiff_span() {
        use jiff_1::Span;
        test_invalid::<Span>("invalid");
        for input in ["PT1H30M", "1h 30m"] {
            let span = Span::try_from_bytes(input.into()).unwrap();
            assert_eq!(span.fieldwise(), Span::new().hours(1).minutes(30).fieldwise());
        }
    }

    #[cfg(feature = "jiff_1")]
    #[test]
    fn try_from_bytes_jiff_signed_duration() {
        use jiff_1::SignedDuration;
        test_valid::<SignedDuration>("PT1H30M", SignedDuration::from_mins(90));
        test_invalid::<SignedDuration>("invalid");
    }

    #[cfg(feature = "rust_decimal_1")]
    #[test]
    fn try_from_bytes_rust_decimal() {
        use rust_decimal_1::Decimal;
        test_valid::<Decimal>("1.50", Decimal::new(150, 2));
        test_invalid::<Decimal>("invalid");
        test_invalid::<Decimal>(Bytes::from_static(&[0x80]));
    }

    #[cfg(feature = "uuid_1")]
    #[test]
    fn try_from_bytes_uuid() {
        use uuid_1::Uuid;
        let expected = Uuid::from_u128(0x550E8400_E29B_41D4_A716_446655440000);
        test_valid::<Uuid>("550e8400-e29b-41d4-a716-446655440000", expected);
        test_invalid::<Uuid>("invalid");
        test_invalid::<Uuid>(Bytes::from_static(&[0x80]));
    }

    #[cfg(feature = "chrono_0_4")]
    #[test]
    fn try_from_bytes_chrono_datetime_fixed() {
        use chrono_0_4::{DateTime, FixedOffset};
        let expected = DateTime::parse_from_rfc3339("2024-01-01T04:20:00Z").unwrap();
        test_valid::<DateTime<FixedOffset>>("2024-01-01T04:20:00Z", expected);
        test_invalid::<DateTime<FixedOffset>>("invalid");
        test_invalid::<DateTime<FixedOffset>>(Bytes::from_static(&[0x80]));
    }

    #[cfg(feature = "chrono_0_4")]
    #[test]
    fn try_from_bytes_chrono_datetime_utc() {
        use chrono_0_4::{DateTime, Utc};
        let expected =
            DateTime::parse_from_rfc3339("2024-01-01T04:20:00Z").unwrap().with_timezone(&Utc);
        test_valid::<DateTime<Utc>>("2024-01-01T04:20:00Z", expected);
        test_invalid::<DateTime<Utc>>(Bytes::from_static(&[0, 159, 146, 150]));
    }
}
