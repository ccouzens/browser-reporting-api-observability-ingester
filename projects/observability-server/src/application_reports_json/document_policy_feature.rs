use serde::{Deserialize, Serialize};

/**
A Document Policy feature identifier reported in `document-policy-violation`
reports.

- <https://w3c.github.io/webappsec-permissions-policy/document-policy.html#reporting>
- <https://chromium.googlesource.com/chromium/src/+/65b9e8130b9d85e8140b47d2c46c6138d63d6b63/third_party/blink/renderer/core/permissions_policy/document_policy_features.json5>
*/
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DocumentPolicyFeature {
    /**
    `expect-no-linked-resources`
    */
    ExpectNoLinkedResources,
    /**
    `force-load-at-top`
    */
    ForceLoadAtTop,
    /**
    `include-js-call-stacks-in-crash-reports`
    */
    IncludeJsCallStacksInCrashReports,
    /**
    `js-profiling`
    */
    JsProfiling,
    /**
    `js-profiling-mode`
    */
    JsProfilingMode,
    /**
    `network-efficiency-guardrails`
    */
    NetworkEfficiencyGuardrails,
    /**
    `sync-xhr`
    */
    SyncXhr,
    /**
    Any other document policy feature string not explicitly enumerated above.
    */
    #[serde(untagged)]
    Other(String),
}
