use serde::{Deserialize, Serialize};

/**
The kind of Cross-Origin-Opener-Policy violation that occurred.

- <https://html.spec.whatwg.org/multipage/browsers.html#coop-reporting>
- <https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Cross-Origin-Opener-Policy>
- <https://github.com/whatwg/html/pull/13507> (aligning access report `type` strings with Chromium and WPT)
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
    A COOP page accessed its opener window.
    */
    AccessFromCoopPageToOpener,
    /**
    A COOP page accessed an opened window (openee).
    */
    AccessFromCoopPageToOpenee,
    /**
    A COOP page accessed another window.
    */
    AccessFromCoopPageToOther,
    /**
    An opener window accessed a COOP page.
    */
    AccessToCoopPageFromOpener,
    /**
    An opened window (openee) accessed a COOP page.
    */
    AccessToCoopPageFromOpenee,
    /**
    Another window accessed a COOP page.
    */
    AccessToCoopPageFromOther,
    /**
    Any other COOP violation type string not explicitly enumerated above.
    */
    #[serde(untagged)]
    Other(String),
}
