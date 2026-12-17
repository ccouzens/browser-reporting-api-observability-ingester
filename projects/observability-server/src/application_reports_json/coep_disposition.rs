use serde::{Deserialize, Serialize};

/**
Whether the violated Cross-Origin-Embedder-Policy was enforced or report-only
(`"enforce"` or `"reporting"`).

- <https://html.spec.whatwg.org/multipage/browsers.html#coep-disposition>
- <https://developer.mozilla.org/en-US/docs/Web/API/CoepViolationReport#disposition>
*/
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CoepDisposition {
    /**
    The policy was enforced (`Cross-Origin-Embedder-Policy`).
    */
    Enforce,
    /**
    The policy was report-only (`Cross-Origin-Embedder-Policy-Report-Only`).
    */
    Reporting,
}
