#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenameCase {
    Snake,
    Kebab,
    Camel,
    Pascal,
    Lower,
    Upper,
}

impl darling::FromMeta for RenameCase {
    fn from_string(value: &str) -> darling::Result<Self> {
        match value {
            "snake_case" => Ok(Self::Snake),
            "kebab-case" => Ok(Self::Kebab),
            "camelCase" => Ok(Self::Camel),
            "PascalCase" => Ok(Self::Pascal),
            "lowercase" => Ok(Self::Lower),
            "UPPERCASE" => Ok(Self::Upper),
            _ => Err(darling::Error::unknown_value_with_alts(
                value,
                &["snake_case", "kebab-case", "camelCase", "PascalCase", "lowercase", "UPPERCASE"],
            )),
        }
    }
}

impl RenameCase {
    pub fn convert_case(self, s: &str) -> String {
        match self {
            Self::Snake => format!("{}", heck::AsSnakeCase(s)),
            Self::Camel => format!("{}", heck::AsLowerCamelCase(s)),
            Self::Kebab => format!("{}", heck::AsKebabCase(s)),
            Self::Pascal => format!("{}", heck::AsPascalCase(s)),
            Self::Lower => s.to_lowercase(),
            Self::Upper => s.to_uppercase(),
        }
    }
}

#[cfg(test)]
#[cfg_attr(all(coverage_nightly, test), coverage(off))]
mod tests {
    use super::*;
    use darling::FromMeta as _;

    fn test_convert_case<const N: usize>(case: RenameCase, should_be: &str, variants: [&str; N]) {
        for variant in variants {
            assert_eq!(case.convert_case(variant), should_be);
        }
    }

    #[test]
    fn convert_case_upper() {
        test_convert_case(
            RenameCase::Upper,
            "UPPERCASE",
            ["UpperCase", "upperCase", "uppercase", "UPPERCASE"],
        );
    }

    #[test]
    fn convert_case_snake() {
        test_convert_case(
            RenameCase::Snake,
            "snake_case",
            ["snake_case", "SnakeCase", "snake-case", "snakeCase"],
        );
    }

    #[test]
    fn convert_case_lower() {
        test_convert_case(
            RenameCase::Lower,
            "lowercase",
            ["LowerCase", "lowerCase", "lowercase", "LOWERCASE"],
        );
    }

    #[test]
    fn convert_case_kebab() {
        test_convert_case(
            RenameCase::Kebab,
            "kebab-case",
            ["kebab-case", "KebabCase", "kebab_case", "kebabCase"],
        );
    }

    #[test]
    fn convert_case_pascal() {
        test_convert_case(
            RenameCase::Pascal,
            "PascalCase",
            ["PascalCase", "pascal_case", "pascal-case", "pascalCase"],
        );
    }

    #[test]
    fn convert_case_camel() {
        test_convert_case(
            RenameCase::Camel,
            "camelCase",
            ["camelCase", "camel_case", "camel-case", "CamelCase"],
        );
    }

    #[test]
    fn from_string_valid() {
        assert_eq!(RenameCase::from_string("snake_case").unwrap(), RenameCase::Snake);
        assert_eq!(RenameCase::from_string("kebab-case").unwrap(), RenameCase::Kebab);
        assert_eq!(RenameCase::from_string("camelCase").unwrap(), RenameCase::Camel);
        assert_eq!(RenameCase::from_string("PascalCase").unwrap(), RenameCase::Pascal);
        assert_eq!(RenameCase::from_string("UPPERCASE").unwrap(), RenameCase::Upper);
        assert_eq!(RenameCase::from_string("lowercase").unwrap(), RenameCase::Lower);
    }

    #[test]
    fn from_string_err() {
        let error = RenameCase::from_string("invalid_case").unwrap_err();
        assert_eq!(
            error.to_string(),
            "Unknown value: `invalid_case`. Available values: `PascalCase`, `UPPERCASE`, `camelCase`, `kebab-case`, `lowercase`, `snake_case`"
        );
    }
}
