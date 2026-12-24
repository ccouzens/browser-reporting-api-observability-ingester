use serde::{Deserialize, Serialize};

/**
The kind of Cross-Origin-Opener-Policy violation that occurred.

- <https://html.spec.whatwg.org/multipage/browsers.html#coop-reporting>
- <https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Cross-Origin-Opener-Policy>
*/
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoopViolationType {
    /**
    A navigation caused a browsing context group switch away from a document
    with a COOP policy.
    */
    NavigationFromResponse,
    /**
    A navigation caused a browsing context group switch to a response with a
    COOP policy.
    */
    NavigationToResponse,
    /**
    A document attempted to access its opener across a COOP boundary.
    */
    AccessToOpener,
    /**
    Any other COOP violation type string not explicitly enumerated above.
    */
    #[serde(untagged)]
    Other(String),
}
