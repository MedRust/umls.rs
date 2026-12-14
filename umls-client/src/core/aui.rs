use crate::dto::display_name::{DisplayName, EmptyString};
use std::str::FromStr;

#[cfg(feature = "schemars")]
use schemars::{JsonSchema, json_schema};

fn is_valid_aui(value: &DisplayName) -> bool {
    let value = value.as_str();
    [8, 9].contains(&value.len())
        && value.starts_with('A')
        && value[1..].bytes().all(|byte| byte.is_ascii_digit())
}

/// Represents [`Aui`] construction and parser error.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Invalid format error.
    #[error("Invalid format: {0}")]
    InvalidFormat(String),

    /// Empty string
    #[error("Empty string")]
    Empty,
}

impl From<EmptyString> for Error {
    fn from(_value: EmptyString) -> Self {
        Error::Empty
    }
}

/// An atom unique identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aui(DisplayName);

impl Aui {
    /// Create new atom unique identifier for given object.
    pub fn new(aui: DisplayName) -> Result<Self, Error> {
        if !is_valid_aui(&aui) {
            return Err(Error::InvalidFormat(aui.as_str().into()));
        }

        Ok(Aui(aui))
    }

    /// Returns a reference of [`DisplayName`].
    pub fn display_name(&self) -> &DisplayName {
        &self.0
    }

    /// Returns a string representation of the object.
    pub fn as_str(&self) -> &str {
        self.display_name().as_str()
    }
}

impl AsRef<str> for Aui {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl TryFrom<DisplayName> for Aui {
    type Error = Error;

    fn try_from(value: DisplayName) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl std::fmt::Display for Aui {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for Aui {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let display_name: DisplayName = s.parse()?;
        Aui::new(display_name)
    }
}

#[cfg(feature = "schemars")]
impl JsonSchema for Aui {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "AUI".into()
    }

    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        json_schema!({
            "type": "string"
        })
    }
}

impl<'de> serde::Deserialize<'de> for Aui {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = DisplayName::deserialize(deserializer)?;
        Self::new(value).map_err(|x| serde::de::Error::custom(x.to_string()))
    }
}

impl serde::Serialize for Aui {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.as_str().serialize(serializer)
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn validate_aui() {
        let strings = [
            "A1234567",
            "A12345678",
            "  A1234567",
            "A1234567   ",
            "    A1234567    ",
        ];
        for value in strings {
            let value = is_valid_aui(&value.try_into().unwrap());
            assert!(value);
        }

        let invalid_strings = ["1234567A", "A12345", "A123456789", "1234A56"];
        for invalid_string in invalid_strings {
            let value = is_valid_aui(&invalid_string.try_into().unwrap());
            assert!(!value);
        }
    }

    #[test]
    fn create_new_aui() {
        let strings = ["A1234567", "A12345678"];
        for value in strings {
            let result = value.parse::<Aui>();
            match result {
                Ok(aui) => {
                    assert_eq!(aui.as_str(), value);
                }
                Err(_) => panic!("Invalid aui format: {}", value),
            }
        }

        let invalid_strings = ["1234567A", "A123456", "A123456789", "1234A56", "1234A567"];
        for invalid_string in invalid_strings {
            let result = invalid_string.parse::<Aui>();
            assert!(matches!(result, Err(Error::InvalidFormat(_))));
        }
    }

    #[test]
    fn format_representation() {
        for string in ["A1234567", "A12345678"] {
            let aui = string.parse::<Aui>().unwrap();
            let display_string = format!("{}", aui);
            assert_eq!(display_string, string);
        }
    }

    #[test]
    fn as_ref_presentation() {
        for string in ["A1234567", "A12345678"] {
            let aui = string.parse::<Aui>().unwrap();
            assert_eq!(aui.as_ref(), string);
        }
    }

    #[cfg(all(test, feature = "schemars"))]
    mod schemars {
        use super::super::*;
        use schemars::schema_for;

        #[test]
        fn generate_json_schema_for_aui() {
            let schema = schema_for!(Aui);
            let json = serde_json::to_value(schema)
                .expect("Valid schema of Aui should be serialize to JSON.");
            assert!(json["title"].is_string());
            assert_eq!(json["title"], "AUI");

            assert!(json["type"].is_string());
            assert_eq!(json["type"], "string");
        }
    }
}
