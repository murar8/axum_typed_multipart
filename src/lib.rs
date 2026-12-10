//! Type-safe `multipart/form-data` handling for [Axum](https://github.com/tokio-rs/axum).
//!
//! ## Installation
//!
//! ```bash
//! cargo add axum_typed_multipart
//! ```
//!
//! ### Features
//!
//! All features are enabled by default.
//!
//! - `chrono_0_4`: Enables support for [`chrono`](chrono_0_4) types (v0.4)
//! - `jiff_1`: Enables support for [`jiff`](jiff_1) types (v1)
//! - `tempfile_3`: Enables support for [`tempfile::NamedTempFile`](tempfile_3::NamedTempFile) (v3)
//! - `uuid_1`: Enables support for [`uuid::Uuid`](uuid_1::Uuid) (v1)
//! - `rust_decimal_1`: Enables support for [`rust_decimal::Decimal`](rust_decimal_1::Decimal) (v1)
//!
//! ## Usage
//!
//! ### Getting started
//!
//! To get started you will need to define a struct with the desired fields and implement the
//! [`TryFromMultipart`] trait. In the vast majority of cases you will want
//! to use the derive macro to generate the implementation automatically.
//!
//! To be able to derive the [`TryFromMultipart`] trait every field in the
//! struct must implement the [`TryFromField`] trait.
//!
//! The [`TryFromField`] trait is implemented by default for the following
//! types:
//! - [`i8`], [`i16`], [`i32`], [`i64`], [`i128`], [`isize`]
//! - [`u8`], [`u16`], [`u32`], [`u64`], [`u128`], [`usize`]
//! - [`f32`], [`f64`]
//! - [`bool`]
//! - [`char`]
//! - [`String`]
//! - [`axum::body::Bytes`]
//! - [`chrono::DateTime`](chrono_0_4::DateTime) (feature: `chrono_0_4`)
//! - [`chrono::NaiveDate`](chrono_0_4::NaiveDate) (feature: `chrono_0_4`)
//! - [`jiff::civil::Date`](jiff_1::civil::Date) (feature: `jiff_1`)
//! - [`jiff::civil::Time`](jiff_1::civil::Time) (feature: `jiff_1`)
//! - [`jiff::civil::DateTime`](jiff_1::civil::DateTime) (feature: `jiff_1`)
//! - [`jiff::civil::ISOWeekDate`](jiff_1::civil::ISOWeekDate) (feature: `jiff_1`)
//! - [`jiff::Timestamp`](jiff_1::Timestamp) (feature: `jiff_1`)
//! - [`jiff::ZonedDateTime`](jiff_1::ZonedDateTime) (feature: `jiff_1`, named zones need a jiff `tzdb-*` feature)
//! - [`jiff::Span`](jiff_1::Span) (feature: `jiff_1`)
//! - [`jiff::SignedDuration`](jiff_1::SignedDuration) (feature: `jiff_1`)
//! - [`tempfile::NamedTempFile`](tempfile_3::NamedTempFile) (feature: `tempfile_3`)
//! - [`uuid::Uuid`](uuid_1::Uuid) (feature: `uuid_1`)
//! - [`rust_decimal::Decimal`](rust_decimal_1::Decimal) (feature: `rust_decimal_1`)
//!
//! If the request body is malformed the request will be aborted with an error.
//!
//! An error will be returned if at least one field is missing, except for [`Option`] and
//! [`Vec`] types, which will be set respectively as [`None`] and `[]`.
//!
//! ```rust,no_run
#![cfg_attr(doc, doc = include_str!("../examples/basic.rs"))]
//! ```
//!
//! ### Optional fields
//!
//! If a field is declared as an [`Option`] the value will default to [`None`] when the field is
//! missing from the request body.
//! ```rust
//! use axum_typed_multipart::TryFromMultipart;
//!
//! #[derive(TryFromMultipart)]
//! struct RequestData {
//!     first_name: Option<String>,
//! }
//! ```
//!
//! ### Renaming fields
//!
//! If you would like to assign a custom name for the source field you can use the `field_name`
//! parameter of the `form_data` attribute.
//! ```rust
//! use axum_typed_multipart::TryFromMultipart;
//!
//! #[derive(TryFromMultipart)]
//! struct RequestData {
//!     #[form_data(field_name = "first_name")]
//!     name: Option<String>,
//! }
//! ```
//!
//! The `rename_all` parameter from the `try_from_multipart` attribute can be used to automatically
//! rename each field of your struct to a specific case. It works the same way as
//! `#[serde(rename_all = "...")]`.
//!
//! Supported cases:
//! - `snake_case`
//! - `camelCase`
//! - `PascalCase`
//! - `kebab-case`
//! - `UPPERCASE`
//! - `lowercase`
//!
//! ```rust
//! use axum_typed_multipart::TryFromMultipart;
//!
//! #[derive(TryFromMultipart)]
//! #[try_from_multipart(rename_all = "UPPERCASE")]
//! struct RequestData {
//!     name: Option<String>, // Will be renamed to `NAME` in the request.
//! }
//! ```
//!
//! NOTE: If the `#[form_data(field_name = "...")]` attribute is specified, the `rename_all` rule
//! will not be applied.
//!
//! ### Default values
//!
//! If the `default` parameter in the `form_data` attribute is present the value will be populated
//! using the type's [`Default`] implementation when the field is not supplied in the request.
//! ```rust
//! use axum_typed_multipart::TryFromMultipart;
//!
//! #[derive(TryFromMultipart)]
//! struct RequestData {
//!     #[form_data(default)]
//!     name: String, // defaults to ""
//! }
//! ```
//!
//! ### Field metadata
//!
//! If you need access to the field metadata (e.g. the field headers like file name or content
//! type) you can use the [`FieldData`] struct to wrap your field.
//! ```rust
//! use axum::body::Bytes;
//! use axum_typed_multipart::{FieldData, TryFromMultipart};
//!
//! #[derive(TryFromMultipart)]
//! struct RequestData {
//!     image: FieldData<Bytes>,
//! }
//! ```
//!
//! ### Field size limits
//!
//! By default, there are no size limits on individual fields. You can set a limit using the
//! `limit` parameter of the `form_data` attribute. The limit accepts human-readable byte units
//! (e.g., `"1MB"`, `"512KB"`, `"1GiB"`) or `"unlimited"` to explicitly disable limits.
//! ```rust
//! use axum::body::Bytes;
//! use axum_typed_multipart::TryFromMultipart;
//!
//! #[derive(TryFromMultipart)]
//! struct RequestData {
//!     #[form_data(limit = "1MB")]
//!     small_file: Bytes,
//!     #[form_data(limit = "unlimited")]
//!     large_file: Bytes,
//! }
//! ```
//!
//! ### Large uploads
//!
//! For large uploads you can save the contents of the field to the file system using
//! [`tempfile::NamedTempFile`](tempfile_3::NamedTempFile). This will efficiently stream the field
//! data directly to the file system, without needing to fit all the data in memory. Once the
//! upload is complete, you can then save the contents to a location of your choice. For more
//! information check out the [`NamedTempFile`](tempfile_3::NamedTempFile) documentation.
//!
//! #### **Note**
//! When handling large uploads you will need to increase the request body size limit using the
//! [`DefaultBodyLimit`](axum::extract::DefaultBodyLimit) middleware.
//! ```rust,no_run
#![cfg_attr(doc, doc = include_str!("../examples/upload.rs"))]
//! ```
//!
//! ### Lists
//!
//! If the incoming request will include multiple fields that share the same name (AKA lists) the
//! field can be declared as a [`Vec`], allowing for all occurrences of the field to be stored.
//!
//! #### **Warning**
//! Field size limits for [`Vec`] fields are applied to **each** occurrence of the field. This means
//! that if you have a 1GiB field limit and the field contains 5 entries, the total size of the
//! request body will be 5GiB.
//! ```rust
//! use axum::http::StatusCode;
//! use axum_typed_multipart::{TryFromMultipart, TypedMultipart};
//!
//! #[derive(TryFromMultipart)]
//! struct RequestData {
//!     names: Vec<String>,
//! }
//! ```
//!
//! ### Strict mode
//!
//! By default, the derive macro will store the last occurrence of a field, and it will ignore
//! unknown fields. This behavior can be changed by using the `strict` parameter in the derive
//! macro. This will make the macro throw an error if the request contains multiple fields with the
//! same name or if it contains unknown fields. In addition, when using strict mode sending fields
//! with a missing or empty name will result in an error.
//! ```rust
//! use axum_typed_multipart::TryFromMultipart;
//!
//! #[derive(TryFromMultipart)]
//! #[try_from_multipart(strict)]
//! struct RequestData {
//!     name: String,
//! }
//! ```
//!
//! ### Enums
//!
//! `axum_typed_multipart` also supports custom enum parsing by deriving the
//! [`TryFromField`] trait:
//! ```rust
//! use axum_typed_multipart::{TryFromField, TryFromMultipart};
//!
//! #[derive(TryFromField)]
//! enum Sex {
//!     Male,
//!     Female,
//! }
//!
//! #[derive(TryFromMultipart)]
//! struct Person {
//!     name: String,
//!     sex: Sex,
//! }
//! ```
//!
//! Enum fields can be renamed in two ways:
//! ```rust
//! use axum_typed_multipart::TryFromField;
//!
//! #[derive(TryFromField)]
//! // Using the `#[try_from_field(rename_all = "...")]` renaming attribute.
//! // Works the same way as the `TryFromMultipart` implementation.
//! #[try_from_field(rename_all = "snake_case")]
//! enum AccountType {
//!     // Or using the `#[field(rename = "...")]` attribute.
//!     #[field(rename = "administrator")]
//!     Admin,
//!     Moderator,
//!     Plain
//! }
//! ```
//!
//! ### Custom types
//!
//! If you would like to use a custom type for a field you need to implement the
//! [`TryFromField`] trait for your type. This will allow the derive macro to
//! generate the [`TryFromMultipart`] implementation automatically. The
//! [`MultipartField`] argument enforces the field size limit, so you can consume
//! it as a stream or delegate to a built-in implementation, e.g.
//! `String::try_from_field(field)`.
//!
//! To implement the [`TryFromField`] trait for external types you will need
//! to create a newtype wrapper and implement the trait for the wrapper.
//! ```rust,no_run
#![cfg_attr(doc, doc = include_str!("../examples/custom_type.rs"))]
//! ```
//!
//! ### Custom error format
//!
//! When using [`TypedMultipart`] as an argument for your handlers, errors are
//! serialized as strings. To customize the error format, use [`BaseMultipart`] instead.
//!
//! To customize the error you will need to define a custom error type and implement
//! [`IntoResponse`](axum::response::IntoResponse) and `From<TypedMultipartError>`.
//! ```rust,no_run
#![cfg_attr(doc, doc = include_str!("../examples/custom_error.rs"))]
//! ```
//!
//! ### Injecting state into the parser
//!
//! Sometimes you may need to access application state during field parsing. This is supported
//! through the [`TryFromFieldWithState`] trait.
//! ```rust,no_run
#![cfg_attr(doc, doc = include_str!("../examples/state.rs"))]
//! ```
//!
//! ### Usage with utoipa
//!
//! [`utoipa`](https://github.com/juhaku/utoipa) can be used to add documentation and automatically
//! generate `openapi.json` specifications. See the [utoipa example](https://github.com/murar8/axum_typed_multipart/tree/main/examples/utoipa.rs)
//! for integration details.
//!
//! Note: File uploads in `utoipa` require `Vec<u8>` which differs from this crate's `Bytes` or
//! [`tempfile::NamedTempFile`](tempfile_3::NamedTempFile). The example shows how to handle this.
//!
//! ### Validation
//!
//! For field validation, consider using the [validator](https://crates.io/crates/validator) crate
//! with [axum-valid](https://crates.io/crates/axum-valid). See the
//! [axum-valid docs](https://docs.rs/axum-valid/0.19.0/axum_valid/#-validatede-modifiede-validifiede-and-validifiedbyrefe)
//! for examples.

#![warn(missing_docs)]
#![cfg_attr(all(coverage_nightly, test), feature(coverage_attribute))]

pub use anyhow;
pub use async_trait::async_trait;
pub use axum_typed_multipart_macros::{TryFromField, TryFromMultipart};

mod base_multipart;
mod field_data;
mod field_metadata;
mod multipart_field;
mod str_to_bool;
mod try_from_bytes;
mod try_from_chunks;
mod try_from_field;
mod try_from_field_with_state;
mod try_from_multipart;
mod try_from_multipart_with_state;
mod typed_multipart;
mod typed_multipart_error;

pub use crate::base_multipart::BaseMultipart;
pub use crate::field_data::FieldData;
pub use crate::field_metadata::FieldMetadata;
pub use crate::multipart_field::MultipartField;
#[expect(deprecated, reason = "TryFromChunks is deprecated")]
pub use crate::try_from_chunks::TryFromChunks;
pub use crate::try_from_field::TryFromField;
pub use crate::try_from_field_with_state::TryFromFieldWithState;
pub use crate::try_from_multipart::TryFromMultipart;
pub use crate::try_from_multipart_with_state::TryFromMultipartWithState;
pub use crate::typed_multipart::TypedMultipart;
pub use crate::typed_multipart_error::TypedMultipartError;
