use serde::{Deserialize, Serialize};

/**
The effective Cross-Origin-Opener-Policy value that triggered a COOP violation
report.

- <https://html.spec.whatwg.org/multipage/browsers.html#cross-origin-opener-policy-value>
- <https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Cross-Origin-Opener-Policy>
- <https://github.com/whatwg/html/pull/13506> (lowercase `"same-origin-plus-coep"`)
*/
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoopPolicy {
    NoopenerAllowPopups,
    RestrictProperties,
    SameOrigin,
    SameOriginAllowPopups,
    SameOriginPlusCoep,
    UnsafeNone,
    /**
    Any other COOP policy string not explicitly enumerated above.
    */
    #[serde(untagged)]
    Other(String),
}
