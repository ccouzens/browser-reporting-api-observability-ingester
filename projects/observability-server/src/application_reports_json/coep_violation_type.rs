use serde::{Deserialize, Serialize};

/**
The kind of Cross-Origin-Embedder-Policy violation that occurred.

- <https://html.spec.whatwg.org/multipage/browsers.html#coep-violation-type>
- <https://developer.mozilla.org/en-US/docs/Web/API/CoepViolationReport#type>
*/
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum CoepViolationType {
    /**
    A subresource request failed a `Cross-Origin-Resource-Policy` check.
    */
    #[serde(rename = "corp")]
    Corp,
    /**
    A navigation failed a Cross-Origin-Embedder-Policy check.
    */
    #[serde(rename = "navigation")]
    Navigation,
    /**
    A worker initialization failed a Cross-Origin-Embedder-Policy check.
    */
    #[serde(rename = "worker initialization")]
    WorkerInitialization,
    /**
    Any other COEP violation type string not explicitly enumerated above.
    */
    #[serde(untagged)]
    Other(String),
}
