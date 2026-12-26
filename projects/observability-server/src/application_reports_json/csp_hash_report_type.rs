use serde::{Deserialize, Serialize};

/**
The subtype of a Content Security Policy hash report.

- <https://w3c.github.io/webappsec-csp/#reporting>
- <https://chromium.googlesource.com/chromium/src/+/65b9e8130b9d85e8140b47d2c46c6138d63d6b63/third_party/blink/renderer/core/frame/csp/content_security_policy.cc#800>
- <https://github.com/WebKit/WebKit/blob/68717c460405b4499a2c9317aa4be7b2ded8bb80/Source/WebCore/loader/SubresourceIntegrity.cpp#L294>
*/
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CspHashReportType {
    /**
    A hash report for a loaded subresource.
    */
    Subresource,
    /**
    Any other CSP hash report subtype string not explicitly enumerated above.
    */
    #[serde(untagged)]
    Other(String),
}
