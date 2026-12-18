use std::{borrow::Cow, num::ParseIntError, str::FromStr};

use chrono::{Datelike, Utc};
use secrecy::{ExposeSecret, SecretString};
use thiserror::Error;
use url::Url;

const API_KEY_PARAM: &str = "apiKey";

#[derive(Debug)]
/// Configuration data used for UMLS HTTP requests.
///
/// Stores the API key, base URL, and release version. HTTP clients are attached
/// to individual search, concept, and atom requests with `with_client()`.
pub struct Config {
    base_url: url::Url,
    api_key: SecretString,
    version: Version,
}

impl Config {
    /// Starts a configuration builder with the supplied UMLS API key.
    ///
    /// The builder defaults to the public UMLS REST endpoint and the
    /// `current` release.
    pub fn builder(api_key: impl Into<SecretString>) -> Builder {
        Builder::new(api_key)
    }

    /// Returns the base URL used to construct UMLS endpoints.
    pub fn base_url(&self) -> &url::Url {
        &self.base_url
    }

    /// Returns the selected UMLS version by value.
    ///
    /// Use [`Version::as_str`] to format it or match [`Version::Release`] to
    /// access the year and release type.
    pub fn version(&self) -> Version {
        self.version
    }

    /// Returns the protected UMLS API key.
    ///
    /// The secret is not exposed unless callers explicitly use
    /// [`secrecy::ExposeSecret`].
    pub fn api_key(&self) -> &SecretString {
        &self.api_key
    }

    /// Returns a info url builder.
    pub fn info_url<'a, T, V>(&'a self, value: V) -> crate::core::url::Info<'a, T, V> {
        crate::core::url::Info::new(self, value)
    }

    /// Returns atom url builder.
    pub fn atom_url<'a, T, O, V>(&'a self, value: V) -> crate::core::url::Atom<'a, T, O, V> {
        crate::core::url::Atom::new(self, value)
    }

    /// Returns definition url builder.
    pub fn definition_url<'a, T, V>(&'a self, value: V) -> crate::core::url::Definition<'a, T, V> {
        crate::core::url::Definition::new(self, value)
    }

    /// Returns relation url builder.
    pub fn relation_url<'a, T, V>(&'a self, value: V) -> crate::core::url::Relation<'a, T, V> {
        crate::core::url::Relation::new(self, value)
    }

    /// Returns parent url builder.
    pub fn parent_url<'a, T, V>(&'a self, value: V) -> crate::core::url::Parent<'a, T, V> {
        crate::core::url::Parent::new(self, value)
    }

    /// Returns search url builder.
    pub fn search_url<'a, V>(&'a self, value: V) -> crate::core::url::Search<'a, V> {
        crate::core::url::Search::new(self, value)
    }

    /// Returns children url builder.
    pub fn children_url<'a, T, V>(&'a self, value: V) -> crate::core::url::Children<'a, T, V> {
        crate::core::url::Children::new(self, value)
    }

    /// Returns ancestor url builder.
    pub fn ancestor_url<'a, T, V>(&'a self, value: V) -> crate::core::url::Ancestor<'a, T, V> {
        crate::core::url::Ancestor::new(value, self)
    }

    /// Injects the API key query parameter into an existing endpoint URL if not already present.
    ///
    /// # Example
    ///
    /// ```
    /// use umls_client::config::Config;
    /// use url::Url;
    ///
    /// let config = Config::builder("my-api-key").build()?;
    /// let url: Url = "https://uts-ws.nlm.nih.gov/rest/content/current/CUI/C0010200".parse()?;
    ///
    /// let authed_url = config.authenticated_url(url);
    /// assert!(authed_url.query().unwrap().contains("apiKey=my-api-key"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn authenticated_url(&self, mut url: url::Url) -> url::Url {
        if !url.query_pairs().any(|(key, _)| key == API_KEY_PARAM) {
            url.query_pairs_mut()
                .append_pair(API_KEY_PARAM, self.api_key().expose_secret())
                .finish();
        }

        url
    }

    /// Returns info url validator object.
    pub fn info_url_validator<'a, T>(
        &'a self,
        url: &'a Url,
    ) -> crate::core::url::validator::Info<'a, T> {
        crate::core::url::validator::Info::new(self, url)
    }

    /// Returns atom url validator object.
    pub fn atom_url_validator<'a, M, T>(
        &'a self,
        url: &'a Url,
    ) -> crate::core::url::validator::Atom<'a, M, T> {
        crate::core::url::validator::Atom::new(self, url)
    }

    /// Returns definition url validator object.
    pub fn definition_url_validator<'a, T>(
        &'a self,
        url: &'a Url,
    ) -> crate::core::url::validator::Definition<'a, T> {
        crate::core::url::validator::Definition::new(self, url)
    }

    /// Returns relation url validator object.
    pub fn relation_url_validator<'a, T>(
        &'a self,
        url: &'a Url,
    ) -> crate::core::url::validator::Relation<'a, T> {
        crate::core::url::validator::Relation::new(self, url)
    }

    /// Returns parent url validator object.
    pub fn parent_url_validator<'a, T>(
        &'a self,
        url: &'a Url,
    ) -> crate::core::url::validator::Parent<'a, T> {
        crate::core::url::validator::Parent::new(self, url)
    }

    /// Returns children url validator object.
    pub fn children_url_validator<'a, T>(
        &'a self,
        url: &'a Url,
    ) -> crate::core::url::validator::Children<'a, T> {
        crate::core::url::validator::Children::new(self, url)
    }

    /// Returns ancestor url validator object.
    pub fn ancestor_url_validator<'a, T>(
        &'a self,
        url: &'a Url,
    ) -> crate::core::url::validator::Ancestor<'a, T> {
        crate::core::url::validator::Ancestor::new(self, url)
    }
}

/// Builder for [`Config`].
pub struct Builder {
    base_url: url::Url,
    api_key: SecretString,
    version: Version,
}

impl Builder {
    /// Creates a builder with the default endpoint and `current` release.
    pub fn new(api_key: impl Into<SecretString>) -> Self {
        Self {
            base_url: "https://uts-ws.nlm.nih.gov/rest".parse().unwrap(),
            api_key: api_key.into(),
            version: Version::Current,
        }
    }

    /// Replaces the UMLS REST base URL.
    ///
    /// This is primarily useful for proxies and test servers.
    /// When the URL contains a path prefix, include a trailing `/` so relative
    /// atom endpoints are appended to that prefix. For example, use
    /// `https://uts-ws.nlm.nih.gov/rest/`, not
    /// `https://uts-ws.nlm.nih.gov/rest`. The builder stores the URL as supplied.
    /// [`Self::build`] rejects URLs whose paths do not end in `/`.
    ///
    /// # Example
    ///
    /// ```
    /// use umls_client::config::Config;
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let config = Config::builder("example-api-key")
    ///     .base_url("https://example.com/proxy/rest/".parse()?)
    ///     .build()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn base_url(mut self, base_url: url::Url) -> Self {
        self.base_url = base_url;
        self
    }

    /// Replaces the API key.
    pub fn api_key(mut self, api_key: impl Into<SecretString>) -> Self {
        self.api_key = api_key.into();
        self
    }

    /// Selects the UMLS release used in endpoint paths.
    ///
    /// Defaults to `current`. CUI-based concept atom requests, including
    /// preferred-atom requests, use this release. Atom requests built from an
    /// explicit URL retain the release in that URL.
    ///
    /// Construct a release with [`Version::Release`] or use [`Version::Current`].
    /// [`Self::build`] accepts release years from 2018 through the current UTC
    /// year, inclusive. It does not check whether the release is published.
    ///
    /// # Example
    ///
    /// ```
    /// use umls_client::config::{Config, ReleaseType, Version};
    ///
    /// let config = Config::builder("example-api-key")
    ///     .version(Version::Release { year: 2018, kind: ReleaseType::AA })
    ///     .build()?;
    /// assert_eq!(config.version().to_string(), "2018AA");
    /// # Ok::<(), umls_client::config::Error>(())
    /// ```
    pub fn version(mut self, version: Version) -> Self {
        self.version = version;
        self
    }

    /// Parses and selects the UMLS release from a string or other fallible input.
    ///
    /// String inputs accept exactly `current` or four ASCII digits followed by
    /// uppercase `AA` or `AB`. Whitespace is not trimmed. Year-range validation
    /// occurs in [`Self::build`], not in this setter.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidVersion`] if conversion fails, including malformed
    /// string lengths, non-digit years, or unsupported release suffixes.
    ///
    /// # Example
    ///
    /// ```
    /// use umls_client::config::{Config, ReleaseType, Version};
    ///
    /// let config = Config::builder("example-api-key")
    ///     .try_version("2018AA")?
    ///     .build()?;
    /// assert_eq!(config.version().to_string(), "2018AA");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn try_version(
        mut self,
        version: impl TryInto<Version, Error = InvalidVersion>,
    ) -> Result<Self, InvalidVersion> {
        self.version = version.try_into()?;
        Ok(self)
    }

    /// Validates the builder and creates a [`Config`].
    ///
    /// # Errors
    ///
    /// Returns [`Error::EmptyApiKey`] when the API key is empty. Returns
    /// [`Error::UnsupportedYear`] for explicit release
    /// years outside 2018 through the current UTC year, inclusive.
    ///
    /// Validation is local and does not make HTTP requests.
    pub fn build(self) -> Result<Config, Error> {
        if self.api_key.expose_secret().is_empty() {
            return Err(Error::EmptyApiKey);
        }

        if let Version::Release { year, .. } = self.version
            && !(2018..=Utc::now().year()).contains(&i32::from(year))
        {
            return Err(Error::UnsupportedYear(year));
        }

        if self.base_url.cannot_be_a_base() {
            return Err(Error::InvalidBaseUrl);
        }

        if !is_http_url(&self.base_url) {
            return Err(Error::NotHttpUrl);
        }

        Ok(Config {
            base_url: self.base_url,
            api_key: self.api_key,
            version: self.version,
        })
    }
}

fn is_http_url(url: &url::Url) -> bool {
    matches!(url.scheme(), "http" | "https")
}

#[derive(Debug, Error)]
#[non_exhaustive]
/// An error produced while validating client configuration.
pub enum Error {
    /// The configured UMLS API key was empty.
    #[error("Empty API Key")]
    EmptyApiKey,
    /// The explicit release year was outside 2018 through the current UTC year.
    #[error("Unsupported year: {0}")]
    UnsupportedYear(u16),

    /// Indicates the base url cannot be a base url.
    #[error("Invalid base url")]
    InvalidBaseUrl,

    /// Indicate base url is not a http url.
    #[error("Not a HTTP Url")]
    NotHttpUrl,
}

#[derive(Debug, thiserror::Error)]
/// An error encountered while parsing a UMLS version string.
pub enum InvalidVersion {
    /// The input length does not match the parser's expected release length.
    #[error("The length should be 6 character long")]
    InvalidLength,

    #[error("Year parse error: {0}")]
    /// The year could not be parsed as an unsigned integer.
    YearParser(#[source] ParseIntError),

    #[error("Release type parser error: {0}")]
    /// The release suffix could not be parsed.
    ReleaseTypeParser(#[source] InvalidRelaseType),

    /// The four-byte year prefix contained a non-ASCII-digit byte.
    #[error("Invalid year format")]
    InvalidYearFormat,
}

#[derive(Debug, thiserror::Error)]
/// An error encountered while parsing a release suffix.
pub enum InvalidRelaseType {
    /// The input failed the release suffix length check.
    #[error("The length should be 2 character long")]
    InvalidLength,

    #[error("Unsupported release type: {0}")]
    /// The input was not a supported release suffix.
    Unsupported(String),
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
/// The AA or AB suffix of a UMLS release identifier.
pub enum ReleaseType {
    /// The AA release within a year.
    AA,
    /// The AB release within a year.
    AB,
}

impl ReleaseType {
    /// Returns the uppercase release suffix used in endpoint paths.
    pub fn as_str(&self) -> &str {
        match self {
            Self::AA => "AA",
            Self::AB => "AB",
        }
    }
}

impl FromStr for ReleaseType {
    type Err = InvalidRelaseType;

    /// Parses a release suffix.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidRelaseType::InvalidLength`] unless the input is two
    /// bytes, or [`InvalidRelaseType::Unsupported`] unless it is exactly `AA`
    /// or `AB`. Parsing is case-sensitive and does not trim whitespace.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() != 2 {
            return Err(InvalidRelaseType::InvalidLength);
        }

        match s {
            "AA" => Ok(Self::AA),
            "AB" => Ok(Self::AB),
            other => Err(InvalidRelaseType::Unsupported(other.into())),
        }
    }
}

impl std::fmt::Display for ReleaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl TryFrom<String> for ReleaseType {
    type Error = InvalidRelaseType;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<&str> for ReleaseType {
    type Error = InvalidRelaseType;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
/// A request for the current UMLS release or an explicitly selected release.
///
/// The type restricts release suffixes to [`ReleaseType`]. Construction itself
/// and parsing do not validate the year range; [`Builder::build`] accepts
/// years from 2018 through the current UTC year, inclusive. Publication
/// availability is not checked.
///
/// # Example
///
/// ```
/// use umls_client::config::{Config, ReleaseType, Version};
///
/// let config = Config::builder("example-api-key")
///     .try_version("2018AB")?
///     .build()?;
/// match config.version() {
///     Version::Current => println!("Using the current release"),
///     Version::Release { year, kind } => {
///         // The copied version contains a u16 and a ReleaseType.
///         assert_eq!(year, 2018);
///         assert_eq!(kind.as_str(), "AB");
///     }
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub enum Version {
    /// Resolve the release through the API's `current` alias.
    Current,
    /// Select a release by year and suffix.
    Release {
        /// The release year; checked against 2018 through the current UTC year
        /// when building a configuration.
        year: u16,
        /// The AA or AB suffix.
        kind: ReleaseType,
    },
}

impl Version {
    /// Formats the version for an endpoint path.
    ///
    /// `Current` borrows `current`; an explicit release allocates its formatted
    /// year and suffix. Years are formatted without zero padding.
    pub fn as_str(&self) -> Cow<'static, str> {
        match self {
            Self::Current => Cow::Borrowed("current"),
            Self::Release { year, kind } => Cow::Owned(format!("{}{}", year, kind)),
        }
    }
}

impl FromStr for Version {
    type Err = InvalidVersion;

    /// Parses exactly `current` or four ASCII digits followed by `AA` or `AB`.
    ///
    /// Parsing is case-sensitive, does not trim whitespace, and does not check
    /// the supported year range. [`Builder::build`] performs that validation.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidVersion::InvalidLength`] for an incorrect byte length,
    /// [`InvalidVersion::InvalidYearFormat`] for non-digit year bytes, or
    /// [`InvalidVersion::ReleaseTypeParser`] for an unsupported suffix.
    /// Integer conversion errors are represented by [`InvalidVersion::YearParser`].
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "current" {
            return Ok(Version::Current);
        }

        if s.len() != 6 {
            return Err(InvalidVersion::InvalidLength);
        }

        if !s.as_bytes()[..4].iter().all(u8::is_ascii_digit) {
            return Err(InvalidVersion::InvalidYearFormat); // New variant.
        }

        let (year, release_type) = s.split_at(4);

        let year: u16 = year.parse().map_err(InvalidVersion::YearParser)?;
        let kind: ReleaseType = release_type
            .parse()
            .map_err(InvalidVersion::ReleaseTypeParser)?;

        Ok(Version::Release { year, kind })
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl TryFrom<String> for Version {
    type Error = InvalidVersion;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<&str> for Version {
    type Error = InvalidVersion;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

#[cfg(test)]
mod tests {

    use clap::error::Result;

    use super::*;

    #[test]
    fn convert_current_version_to_string() {
        let version = Version::Current.as_str();
        assert_eq!(version, "current");
    }

    #[test]
    fn convert_explicity_release_version_to_string() {
        let version = Version::Release {
            year: 2021,
            kind: ReleaseType::AA,
        };
        assert_eq!(version.as_str(), "2021AA");
    }

    #[test]
    fn invalid_version_parser_with_invalid_length_string() {
        let result = "VERSION2020AA".parse::<Version>();
        assert!(matches!(result, Err(InvalidVersion::InvalidLength)));
    }

    #[test]
    fn invalid_version_parser_with_invalid_year() {
        let result = "AA2018".parse::<Version>();
        assert!(matches!(result, Err(InvalidVersion::InvalidYearFormat)));
    }

    #[test]
    fn invalid_version_perser_with_unsupported_release_type() {
        let result = "2021BA".parse::<Version>();
        match result {
            Err(InvalidVersion::ReleaseTypeParser(e)) => {
                assert!(matches!(e, InvalidRelaseType::Unsupported(..)));
            }
            other => panic!("Expected release type parser error, but got {:?}", other),
        }
    }

    #[test]
    fn convert_release_type_from_string() -> Result<(), Box<dyn std::error::Error>> {
        let release_type: ReleaseType = "AA".parse()?;
        assert_eq!(release_type, ReleaseType::AA);

        let release_type: ReleaseType = "AB".parse()?;
        assert_eq!(release_type, ReleaseType::AB);

        Ok(())
    }

    #[test]
    fn default_configuration() -> Result<(), Box<dyn std::error::Error>> {
        let config = Config::builder("apiKey").build()?;
        assert_eq!(config.version(), Version::Current);
        assert_eq!(config.api_key().expose_secret(), "apiKey");
        assert_eq!(
            config.base_url().as_str(),
            "https://uts-ws.nlm.nih.gov/rest"
        );

        Ok(())
    }

    #[test]
    fn failed_on_version_year_less_then_2018() -> Result<(), Box<dyn std::error::Error>> {
        let result = Config::builder("apiKey").try_version("2017AA")?.build();

        match result {
            Err(Error::UnsupportedYear(year)) => {
                assert_eq!(year, 2017);
            }
            other => panic!("Expected unsupported year, but got {:?}", other),
        }

        Ok(())
    }

    #[test]
    fn success_version_parser() {
        assert!("2018AA".parse::<Version>().is_ok());
        assert!("2021AB".parse::<Version>().is_ok());
        assert!("2021AA".parse::<Version>().is_ok());
    }

    #[test]
    fn failed_version_parser() {
        assert!("123éA".parse::<Version>().is_err());
        assert!("+123AA".parse::<Version>().is_err());
        assert!("CURRENT".parse::<Version>().is_err());
    }

    #[test]
    fn test_version_more_then_current_year() {
        let current_year = Utc::now().year();
        let future_year = (current_year + 10).try_into().unwrap();
        let result = Config::builder("apiKey")
            .version(Version::Release {
                year: future_year,
                kind: ReleaseType::AA,
            })
            .build();

        assert!(result.is_err());
        matches!(result, Err(Error::UnsupportedYear(..)));
    }

    #[test]
    fn cannot_be_a_base_url() -> Result<(), Box<dyn std::error::Error>> {
        let result = Config::builder("some_api_key")
            .base_url("data:text/plain,Stuff".parse()?)
            .build();

        assert!(matches!(result, Err(Error::InvalidBaseUrl)));

        Ok(())
    }

    #[test]
    fn not_a_http_url() -> Result<(), Box<dyn std::error::Error>> {
        let urls = ["ftp://rms@example.com", "unix:/run/foo.socket"];

        for url in urls {
            let result = Config::builder("some_api_key")
                .base_url(url.parse()?)
                .build();

            assert!(matches!(result, Err(Error::NotHttpUrl)));
        }

        Ok(())
    }

    #[test]
    fn authenticate_url_when_not_exists() -> Result<(), Box<dyn std::error::Error>> {
        let config = Config::builder("some_api_key")
            .base_url("http://localhost:8080/rest".parse()?)
            .build()?;

        let url = "http://localhost:8080/rest/api".parse()?;
        let url = config.authenticated_url(url);
        assert_eq!(
            url.as_str(),
            "http://localhost:8080/rest/api?apiKey=some_api_key"
        );

        Ok(())
    }

    #[test]
    fn skip_authentication_when_exists() -> Result<(), Box<dyn std::error::Error>> {
        let config = Config::builder("some_api_key")
            .base_url("http://localhost:8080/rest".parse()?)
            .build()?;

        let url = "http://localhost:8080/rest/api?apiKey=existing_apiKey".parse()?;
        let url = config.authenticated_url(url);
        assert_eq!(
            url.as_str(),
            "http://localhost:8080/rest/api?apiKey=existing_apiKey"
        );

        Ok(())
    }
}
