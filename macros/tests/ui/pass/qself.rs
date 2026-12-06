//! Qualified-self types whose path spells a known signature must not match it.

#![expect(dead_code, reason = "compile-only fixtures")]

mod core {
    #[expect(non_camel_case_types, reason = "mimics `core::option::Option`")]
    pub trait option {
        type Option;
    }

    impl option for String {
        type Option = String;
    }
}

#[derive(axum_typed_multipart::TryFromMultipart)]
struct QSelf {
    name: <String as core::option>::Option,
}

fn main() {}
