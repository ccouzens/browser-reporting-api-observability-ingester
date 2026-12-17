use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use user_agent_classifier::{Classification, parse};
use yoke::{Yoke, Yokeable};

#[derive(Debug, Clone, Copy, Yokeable)]
struct YokedClassification<'a>(Classification<&'a str>);

/**
A `User-Agent` header value that preserves the original string for JSON
serialization while eagerly parsing [`Classification`] upon creation, yoking the
zero-copy [`Classification`] directly to its backing `String`.

- <https://w3c.github.io/reporting/#report-user-agent>
- <https://www.w3.org/TR/reporting-1/#report-user-agent>
*/
pub struct UserAgent(Yoke<YokedClassification<'static>, String>);

impl UserAgent {
    /**
    Creates a new [`UserAgent`] and immediately parses its [`Classification`]
    borrowing directly from the owned `String`.
    */
    pub fn new(raw: impl Into<String>) -> Self {
        Self(Yoke::attach_to_cart(raw.into(), |s| {
            YokedClassification(parse(s))
        }))
    }

    /**
    Returns the raw, unmodified `User-Agent` string.
    */
    pub fn as_str(&self) -> &str {
        self.0.backing_cart()
    }

    /**
    Returns the pre-parsed [`Classification`] for this `User-Agent`.
    */
    pub fn classification(&self) -> &Classification<&'_ str> {
        &self.0.get().0
    }
}

impl PartialEq for UserAgent {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for UserAgent {}

impl fmt::Debug for UserAgent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserAgent")
            .field("raw", &self.as_str())
            .field("classification", self.classification())
            .finish()
    }
}

impl AsRef<str> for UserAgent {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl From<String> for UserAgent {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<&str> for UserAgent {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl<'de> Deserialize<'de> for UserAgent {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(Self::new(raw))
    }
}

impl Serialize for UserAgent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use user_agent_classifier::{Browser, BrowserName, Engine, EngineName, Platform, PlatformName};

    use super::*;

    #[test]
    fn test_serde_round_trip_and_eager_classification() {
        let raw_json = r#""Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.0.0 Safari/537.36""#;
        let ua: UserAgent = serde_json::from_str(raw_json).unwrap();
        assert_eq!(
            ua.as_str(),
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.0.0 Safari/537.36"
        );
        assert!(matches!(
            *ua.classification(),
            Classification {
                is_mobile: false,
                is_webview: false,
                is_bot: false,
                platform: Some(Platform {
                    name: PlatformName::Linux,
                    version: None,
                    is_version_frozen: false,
                    ..
                }),
                engine: Some(Engine {
                    name: EngineName::Blink,
                    version: Some((156, 0, 0)),
                    ..
                }),
                browser: Some(Browser {
                    name: BrowserName::Sliced("Chrome"),
                    version: Some((156, 0, 0)),
                    ..
                }),
                ..
            }
        ));
        assert_eq!(serde_json::to_string(&ua).unwrap(), raw_json);
    }
}
