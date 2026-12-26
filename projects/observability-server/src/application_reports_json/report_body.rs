use super::{
    BlockedUrl, CoepViolationType, ConnectionAllowlistConnection, CoopPolicy, CoopViolationType,
    CrashReason, CspDirective, CspHashReportType, Disposition, DocumentPolicyFeature,
    DocumentVisibilityState, HttpMethod, NetworkErrorPhase, NetworkErrorProtocol, NetworkErrorType,
    PermissionsPolicyFeature, RequestDestination, StrippedUrl,
    serde_helpers::{anticipated_removal_timestamp, empty_string_as_none},
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, net::IpAddr};

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(
    tag = "type",
    content = "body",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum ReportBody {
    /**
    Cross-Origin-Embedder-Policy (COEP) Violation Reports

    COEP violation reports indicate that a document or worker with a
    `Cross-Origin-Embedder-Policy` or `Cross-Origin-Embedder-Policy-Report-Only`
    header attempted to load a cross-origin resource, navigate a frame, or
    initialize a worker that violated the embedder policy.

    Specifications & Documentation:
    - <https://html.spec.whatwg.org/multipage/browsers.html#coep>
    - <https://developer.mozilla.org/en-US/docs/Web/API/CoepViolationReport>

    Browser Implementations:
    - Chromium (content):
      - <https://chromium.googlesource.com/chromium/src/+/65b9e8130b9d85e8140b47d2c46c6138d63d6b63/content/browser/network/cross_origin_embedder_policy_reporter.cc>
    - Gecko (Firefox): Not implemented
    - WebKit (Safari):
      - <https://github.com/WebKit/WebKit/blob/68717c460405b4499a2c9317aa4be7b2ded8bb80/Source/WebCore/loader/CrossOriginEmbedderPolicy.cpp>
    */
    Coep {
        /**
        The URL of the resource, navigation, or worker that was blocked (or
        would have been blocked), stripped for use in reports.

        - <https://developer.mozilla.org/en-US/docs/Web/API/CoepViolationReport#blockedurl>
        */
        #[serde(rename = "blockedURL")]
        blocked_url: Option<StrippedUrl>,
        /**
        The Fetch request destination of the blocked resource (for example,
        `"image"` or `"script"`), when applicable.

        - <https://developer.mozilla.org/en-US/docs/Web/API/CoepViolationReport#destination>
        */
        #[serde(default, deserialize_with = "empty_string_as_none")]
        destination: Option<RequestDestination>,
        /**
        Whether the violated COEP policy was enforced (`"enforce"`) or
        report-only (`"reporting"`).

        - <https://developer.mozilla.org/en-US/docs/Web/API/CoepViolationReport#disposition>
        */
        #[serde(with = "super::disposition::enforce_or_reporting")]
        disposition: Disposition,
        /**
        The kind of COEP violation (`"corp"`, `"navigation"`, or
        `"worker initialization"`).

        - <https://developer.mozilla.org/en-US/docs/Web/API/CoepViolationReport#type>
        */
        r#type: CoepViolationType,
    },
    /**
    Cross-Origin-Opener-Policy (COOP) Violation Reports

    COOP violation reports indicate that a navigation caused a browsing context
    group switch or that a cross-origin window attempted to access properties
    across a COOP isolation boundary.

    Specifications & Documentation:
    - <https://html.spec.whatwg.org/multipage/browsers.html#coop-reporting>
    - <https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Cross-Origin-Opener-Policy>
    - <https://github.com/whatwg/html/pull/13506>
    - <https://github.com/whatwg/html/pull/13507>
    */
    Coop {
        /**
        Whether the violated COOP policy was enforced (`"enforce"`) or
        report-only (`"reporting"`).
        */
        #[serde(with = "super::disposition::enforce_or_reporting")]
        disposition: Disposition,
        /**
        The effective COOP policy value that triggered the report (for example,
        `"same-origin-plus-coep"`).
        */
        effective_policy: CoopPolicy,
        /**
        The sanitized URL of the next document in a `navigation-from-response`
        report.
        */
        #[serde(
            default,
            rename = "nextResponseURL",
            deserialize_with = "empty_string_as_none"
        )]
        next_response_url: Option<StrippedUrl>,
        /**
        The sanitized URL of the previous document in a `navigation-to-response`
        report.
        */
        #[serde(
            default,
            rename = "previousResponseURL",
            deserialize_with = "empty_string_as_none"
        )]
        previous_response_url: Option<StrippedUrl>,
        /**
        The referrer URL associated with the navigation, when present.
        */
        #[serde(default, deserialize_with = "empty_string_as_none")]
        referrer: Option<StrippedUrl>,
        /**
        The kind of COOP violation (for example, `"navigation-from-response"`).
        */
        r#type: CoopViolationType,
        /**
        The JavaScript property accessed across the COOP boundary, in access
        violation reports.
        */
        #[serde(default)]
        property: Option<String>,
        /**
        The URL of the script that attempted the cross-origin access, when
        present.
        */
        #[serde(default, deserialize_with = "empty_string_as_none")]
        source_file: Option<StrippedUrl>,
        /**
        The line number in `sourceFile` where the access occurred.
        */
        #[serde(default)]
        line_number: Option<u32>,
        /**
        The column number in `sourceFile` where the access occurred.
        */
        #[serde(default)]
        column_number: Option<u32>,
        /**
        The sanitized URL of the opener window, in access violation reports.
        */
        #[serde(
            default,
            rename = "openerURL",
            deserialize_with = "empty_string_as_none"
        )]
        opener_url: Option<StrippedUrl>,
        /**
        The sanitized URL of the opened window (openee), in access violation
        reports.
        */
        #[serde(
            default,
            rename = "openeeURL",
            deserialize_with = "empty_string_as_none"
        )]
        openee_url: Option<StrippedUrl>,
        /**
        The sanitized initial URL of the popup window, in access violation
        reports.
        */
        #[serde(
            default,
            rename = "initialPopupURL",
            deserialize_with = "empty_string_as_none"
        )]
        initial_popup_url: Option<StrippedUrl>,
        /**
        The sanitized URL of the other document, in access violation reports.
        */
        #[serde(
            default,
            rename = "otherDocumentURL",
            deserialize_with = "empty_string_as_none"
        )]
        other_document_url: Option<StrippedUrl>,
    },
    /**
    Connection Allowlist Violation Reports

    Connection allowlist violation reports indicate that a context (such as a
    Document or Worker) attempted to connect to a destination not permitted by
    an active or report-only Connection Allowlist policy.

    Specifications & Documentation:
    - <https://wicg.github.io/connection-allowlists/#reporting>
    - <https://wicg.github.io/connection-allowlists/#dictdef-connectionallowlistviolationreport>
    - <https://developer.mozilla.org/en-US/docs/Web/API/ReportingObserver>
    - <https://developer.chrome.com/blog/connection-allowlists>

    Browser Implementations:
    - Chromium (Blink):
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/connection_allowlist_violation_report_body.idl>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/connection_allowlist_violation_report_body.h>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/connection_allowlist_violation_report_body.cc>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/modules/peerconnection/rtc_peer_connection.cc>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/services/network/network_service_network_delegate.cc>
    - Gecko (Firefox):
      - <https://github.com/mozilla-firefox/firefox/blob/76881a5ec75f46263b00a2feb9d2d513c922b342/dom/reporting/ConnectionAllowlistViolationReportBody.h>
      - <https://github.com/mozilla-firefox/firefox/blob/76881a5ec75f46263b00a2feb9d2d513c922b342/dom/reporting/ConnectionAllowlistViolationReportBody.cpp>
      - <https://github.com/mozilla/standards-positions/issues/1322>
    - WebKit (Safari): Not implemented
      - <https://github.com/WebKit/standards-positions/issues/583>
    */
    ConnectionAllowlist {
        /**
        environment’s creation URL, stripped for use in reports.

        - <https://wicg.github.io/connection-allowlists/#dom-connectionallowlistviolationreport-url>
        - <https://wicg.github.io/connection-allowlists/#reporting>
        */
        url: Option<StrippedUrl>,
        /**
        ConnectionAllowlistViolationReport’s connection is the serialized URL of
        the connection which violated the allowlist.

        If resource URL is a URL, then resource URL, stripped for use in
        reports. Otherwise, resource URL.

        - <https://wicg.github.io/connection-allowlists/#dom-connectionallowlistviolationreport-connection>
        - <https://wicg.github.io/connection-allowlists/#reporting>
        */
        connection: ConnectionAllowlistConnection,
        /**
        ConnectionAllowlistViolationReport’s allowlist is the allowlist which
        was violated.

        A new list containing the result of serializing each pattern in
        allowlist’s allowlist.

        - <https://wicg.github.io/connection-allowlists/#dom-connectionallowlistviolationreport-allowlist>
        - <https://wicg.github.io/connection-allowlists/#connection-allowlists>
        - <https://wicg.github.io/connection-allowlists/#reporting>
        - <https://urlpattern.spec.whatwg.org/>
        */
        allowlist: Option<Vec<String>>,
        /**
        ConnectionAllowlistViolationReport’s disposition is the allowlist’s
        disposition.

        - <https://wicg.github.io/connection-allowlists/#dom-connectionallowlistviolationreport-disposition>
        - <https://wicg.github.io/connection-allowlists/#enumdef-connectionallowlistdisposition>
        - <https://wicg.github.io/connection-allowlists/#connection-allowlists>
        - <https://wicg.github.io/connection-allowlists/#reporting>
        */
        disposition: Disposition,
    },
    /**
    Crash Reports

    Crash reports indicate that the user was unable to continue using the page
    because the browser (or one of its processes necessary for the page)
    crashed.

    Specifications & Documentation:
    - <https://wicg.github.io/crash-reporting/#crash-report>
    - <https://wicg.github.io/crash-reporting/#dictdef-crashreportbody>
    - <https://developer.mozilla.org/en-US/docs/Web/API/CrashReport>

    Browser Implementations:
    - Chromium (Blink / content):
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/content/browser/renderer_host/render_frame_host_impl.cc>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/crash_report_context.idl>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/crash_report_context.h>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/crash_report_context.cc>
    - Gecko (Firefox):
      - <https://github.com/mozilla-firefox/firefox/blob/76881a5ec75f46263b00a2feb9d2d513c922b342/dom/reporting/CrashReport.h>
      - <https://github.com/mozilla-firefox/firefox/blob/76881a5ec75f46263b00a2feb9d2d513c922b342/dom/reporting/CrashReport.cpp>
      - <https://github.com/mozilla/standards-positions/issues/288>
      - <https://github.com/mozilla/standards-positions/issues/1271>
    - WebKit (Safari): Not implemented
      - <https://github.com/WebKit/standards-positions/issues/456>
      - <https://github.com/WebKit/standards-positions/issues/528>
    */
    Crash {
        /**
        A more specific classification of the type of crash that occured, if
        known, or omitted otherwise.

        - <https://wicg.github.io/crash-reporting/#dom-crashreportbody-reason>
        - <https://wicg.github.io/crash-reporting/#crashreportbody-reason>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CrashReport#reason>
        */
        reason: Option<CrashReason>,
        /**
        The string representation of the JavaScript call stack at the time of
        the crash, if all of the following are true, or omitted otherwise:
        - The crash reason is "unresponsive".
        - The policy value for include-js-call-stacks-in-crash-reports in the
          Document which crashed is true.
        - The call stack can be recovered from the crashed document.

        The string representation used for stack is the same as that used by
        the Error.prototype.stack property.

        - <https://wicg.github.io/crash-reporting/#dom-crashreportbody-stack>
        - <https://wicg.github.io/crash-reporting/#crashreportbody-stack>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CrashReport#stack>
        */
        stack: Option<String>,
        /**
        A boolean representing whether the Document that crashed belonged to a
        top-level traversable, or not.

        - <https://wicg.github.io/crash-reporting/#dom-crashreportbody-is_top_level>
        - <https://wicg.github.io/crash-reporting/#crashreportbody-is_top_level>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CrashReport#is_top_level>
        */
        #[serde(rename = "is_top_level")]
        is_top_level: Option<bool>,
        /**
        The string value "visible" or "hidden", matching the
        DocumentVisibilityState enum that is exposed to the web platform, via
        Document.visibilityState. It represents whether the visual viewport
        that the crashed Document was hosted in was visible at all, or fully
        occluded.

        - <https://wicg.github.io/crash-reporting/#dom-crashreportbody-visibility_state>
        - <https://wicg.github.io/crash-reporting/#crashreportbody-visibility_state>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CrashReport#visibility_state>
        */
        #[serde(rename = "visibility_state")]
        visibility_state: Option<DocumentVisibilityState>,
        /**
        A JSON dictionary of arbitrary key/value data obtained by deserializing
        the memory buffer in user agent’s crash report buffers map, identified
        by a crashing Document’s CrashReportContext’s backing buffer ID member.
        This buffer is deserialized as a JSON-formatted string, and its keys
        and values are appended to this any object member of the
        CrashReportBody.

        - <https://wicg.github.io/crash-reporting/#dom-crashreportbody-crash_report_api>
        - <https://wicg.github.io/crash-reporting/#crashreportbody-crash_report_api>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CrashReport#crash_report_api>
        */
        #[serde(rename = "crash_report_api")]
        crash_report_api: Option<BTreeMap<String, String>>,
    },
    /**
    Content Security Policy Hash Reports

    CSP hash reports provide the computed integrity hash of loaded subresources
    when a policy includes `'report-sha256'` (or another `'report-*'` hash
    keyword).

    Specifications & Documentation:
    - <https://w3c.github.io/webappsec-csp/#reporting>

    Browser Implementations:
    - Chromium (Blink):
      - <https://chromium.googlesource.com/chromium/src/+/65b9e8130b9d85e8140b47d2c46c6138d63d6b63/third_party/blink/renderer/core/frame/csp/csp_hash_report_body.cc>
    - Gecko (Firefox): Not implemented
    - WebKit (Safari):
      - <https://github.com/WebKit/WebKit/blob/68717c460405b4499a2c9317aa4be7b2ded8bb80/Source/WebCore/loader/SubresourceIntegrity.cpp#L290>
    */
    CspHash {
        /**
        The URL of the document that loaded the subresource, when included.
        */
        #[serde(
            default,
            rename = "documentURL",
            deserialize_with = "empty_string_as_none"
        )]
        document_url: Option<StrippedUrl>,
        /**
        The URL of the loaded subresource, stripped for use in reports.
        */
        #[serde(
            default,
            rename = "subresourceURL",
            deserialize_with = "empty_string_as_none"
        )]
        subresource_url: Option<StrippedUrl>,
        /**
        The computed integrity hash string (for example, `"sha256-..."`).
        */
        #[serde(default, deserialize_with = "empty_string_as_none")]
        hash: Option<String>,
        /**
        The hash report subtype (currently `"subresource"`).
        */
        #[serde(default, deserialize_with = "empty_string_as_none")]
        r#type: Option<CspHashReportType>,
        /**
        The Fetch request destination of the subresource (currently `"script"`).
        */
        #[serde(default, deserialize_with = "empty_string_as_none")]
        destination: Option<RequestDestination>,
    },
    /**
    Content Security Policy Violation Reports

    CSP violation reports indicate that a resource or action on a page violated
    an active or report-only Content Security Policy.

    Specifications & Documentation:
    - <https://w3c.github.io/webappsec-csp/#reporting>
    - <https://w3c.github.io/webappsec-csp/#cspviolationreportbody>
    - <https://w3c.github.io/webappsec-csp/#framework-violation>
    - <https://developer.mozilla.org/en-US/docs/Web/API/CSPViolationReport>
    - <https://web.dev/articles/csp>

    Browser Implementations:
    - Chromium (Blink):
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/csp/csp_violation_report_body.idl>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/csp/csp_violation_report_body.h>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/csp/csp_violation_report_body.cc>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/location_report_body.h>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/location_report_body.cc>
    - Gecko (Firefox):
      - <https://github.com/mozilla-firefox/firefox/blob/5866b3015de8fc803012d8ab800d8c38df1ea5e8/dom/reporting/CSPViolationReportBody.h>
      - <https://github.com/mozilla-firefox/firefox/blob/5866b3015de8fc803012d8ab800d8c38df1ea5e8/dom/reporting/CSPViolationReportBody.cpp>
    - WebKit (Safari):
      - <https://github.com/WebKit/WebKit/blob/2ea5b33be7f0ffde238363fa949ca0eb33aa3565/Source/WebCore/page/csp/CSPViolationReportBody.h>
      - <https://github.com/WebKit/WebKit/blob/2ea5b33be7f0ffde238363fa949ca0eb33aa3565/Source/WebCore/page/csp/CSPViolationReportBody.cpp>
    */
    CspViolation {
        /**
        Each violation has a global object, which is the global object whose
        policy has been violated.

        Each violation has a url which is its global object’s URL.

        - <https://w3c.github.io/webappsec-csp/#dom-cspviolationreportbody-documenturl>
        - <https://w3c.github.io/webappsec-csp/#violation-url>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CSPViolationReport#documenturl>
        */
        #[serde(rename = "documentURL")]
        document_url: StrippedUrl,
        /**
        Each violation has a referrer, which is either null, or a URL. It
        represents the referrer of the resource whose policy was violated.

        - <https://w3c.github.io/webappsec-csp/#dom-cspviolationreportbody-referrer>
        - <https://w3c.github.io/webappsec-csp/#violation-referrer>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CSPViolationReport#referrer>
        */
        #[serde(default, deserialize_with = "empty_string_as_none")]
        referrer: Option<StrippedUrl>,
        /**
        Each violation has a resource, which is either null, "inline", "eval",
        "wasm-eval", "trusted-types-policy", "trusted-types-sink", or a URL. It
        represents the resource which violated the policy.

        - <https://w3c.github.io/webappsec-csp/#dom-cspviolationreportbody-blockedurl>
        - <https://w3c.github.io/webappsec-csp/#violation-resource>
        - <https://w3c.github.io/webappsec-csp/#obtain-violation-blocked-uri>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CSPViolationReport#blockedurl>
        */
        // WebKit unconditionally serializes blockedURL as a string, which can be "":
        // https://github.com/WebKit/WebKit/blob/68717c460405b4499a2c9317aa4be7b2ded8bb80/Source/WebCore/page/csp/CSPViolationReportBody.cpp#L110
        #[serde(
            default,
            rename = "blockedURL",
            deserialize_with = "empty_string_as_none"
        )]
        blocked_url: Option<BlockedUrl>,
        /**
        Each violation has an effective directive which is a non-empty string
        representing the directive whose enforcement caused the violation.

        - <https://w3c.github.io/webappsec-csp/#dom-cspviolationreportbody-effectivedirective>
        - <https://w3c.github.io/webappsec-csp/#violation-effective-directive>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CSPViolationReport#effectivedirective>
        */
        effective_directive: CspDirective,
        /**
        Each violation has a policy, which is the policy that has been
        violated.

        - <https://w3c.github.io/webappsec-csp/#dom-cspviolationreportbody-originalpolicy>
        - <https://w3c.github.io/webappsec-csp/#violation-policy>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CSPViolationReport#originalpolicy>
        */
        original_policy: String,
        /**
        Each violation has a source file, which is either null, or a URL.

        - <https://w3c.github.io/webappsec-csp/#dom-cspviolationreportbody-sourcefile>
        - <https://w3c.github.io/webappsec-csp/#violation-source-file>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CSPViolationReport#sourcefile>
        */
        // WebKit guards sourceFile with !isNull() rather than !isEmpty(), so it can be "":
        // https://github.com/WebKit/WebKit/blob/68717c460405b4499a2c9317aa4be7b2ded8bb80/Source/WebCore/page/csp/CSPViolationReportBody.cpp#L114-L115
        #[serde(default, deserialize_with = "empty_string_as_none")]
        source_file: Option<Box<StrippedUrl>>,
        /**
        Each violation has a sample, which is a string.

        - <https://w3c.github.io/webappsec-csp/#dom-cspviolationreportbody-sample>
        - <https://w3c.github.io/webappsec-csp/#violation-sample>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CSPViolationReport#sample>
        */
        #[serde(default, deserialize_with = "empty_string_as_none")]
        sample: Option<String>,
        /**
        Each violation has a disposition, which is the disposition of the
        policy that has been violated.

        - <https://w3c.github.io/webappsec-csp/#dom-cspviolationreportbody-disposition>
        - <https://w3c.github.io/webappsec-csp/#violation-disposition>
        - <https://w3c.github.io/webappsec-csp/#enumdef-securitypolicyviolationeventdisposition>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CSPViolationReport#disposition>
        */
        disposition: Disposition,
        /**
        Each violation has a status, which is a non-negative integer
        representing the HTTP status code of the resource for which the global
        object was instantiated.

        - <https://w3c.github.io/webappsec-csp/#dom-cspviolationreportbody-statuscode>
        - <https://w3c.github.io/webappsec-csp/#violation-status>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CSPViolationReport#statuscode>
        */
        status_code: u16,
        /**
        Each violation has a line number, which is a non-negative integer.

        - <https://w3c.github.io/webappsec-csp/#dom-cspviolationreportbody-linenumber>
        - <https://w3c.github.io/webappsec-csp/#violation-line-number>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CSPViolationReport#linenumber>
        */
        line_number: Option<u32>,
        /**
        Each violation has a column number, which is a non-negative integer.

        - <https://w3c.github.io/webappsec-csp/#dom-cspviolationreportbody-columnnumber>
        - <https://w3c.github.io/webappsec-csp/#violation-column-number>
        - <https://developer.mozilla.org/en-US/docs/Web/API/CSPViolationReport#columnnumber>
        */
        column_number: Option<u32>,
    },
    /**
    Deprecation Reports

    Deprecation reports indicate that a page has used a feature or API that is
    expected to be removed in a future version of the browser.

    Specifications & Documentation:
    - <https://wicg.github.io/deprecation-reporting/#deprecation-report>
    - <https://wicg.github.io/deprecation-reporting/#deprecationreportbody>
    - <https://developer.mozilla.org/en-US/docs/Web/API/DeprecationReport>
    - <https://web.dev/articles/reportingobserver>

    Browser Implementations:
    - Chromium (Blink):
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/deprecation/deprecation_report_body.idl>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/deprecation/deprecation_report_body.h>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/deprecation/deprecation_report_body.cc>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/deprecation/deprecation.cc>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/location_report_body.h>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/location_report_body.cc>
    - Gecko (Firefox):
      - <https://github.com/mozilla-firefox/firefox/blob/5866b3015de8fc803012d8ab800d8c38df1ea5e8/dom/reporting/DeprecationReportBody.h>
      - <https://github.com/mozilla-firefox/firefox/blob/5866b3015de8fc803012d8ab800d8c38df1ea5e8/dom/reporting/DeprecationReportBody.cpp>
    - WebKit (Safari):
      - <https://github.com/WebKit/WebKit/blob/2ea5b33be7f0ffde238363fa949ca0eb33aa3565/Source/WebCore/Modules/reporting/DeprecationReportBody.h>
      - <https://github.com/WebKit/WebKit/blob/2ea5b33be7f0ffde238363fa949ca0eb33aa3565/Source/WebCore/Modules/reporting/DeprecationReportBody.cpp>
    */
    Deprecation {
        /**
        An implementation-defined string identifying the feature or API that
        will be removed. This string can be used for grouping and counting
        related reports.

        - <https://wicg.github.io/deprecation-reporting/#dom-deprecationreportbody-id>
        - <https://developer.mozilla.org/en-US/docs/Web/API/DeprecationReport#id>
        */
        id: String,
        /**
        A JavaScript Date object (rendered as an ISO 8601 string) indicating
        roughly when the browser version without the specified API will be
        generally available (excluding "beta" or other pre-release channels).
        This value should be used to sort or prioritize warnings. If unknown,
        this field should be null, and the deprecation should be considered low
        priority (removal may not actually occur).

        - <https://wicg.github.io/deprecation-reporting/#dom-deprecationreportbody-anticipatedremoval>
        - <https://developer.mozilla.org/en-US/docs/Web/API/DeprecationReport#anticipatedremoval>
        */
        #[serde(default, deserialize_with = "anticipated_removal_timestamp")]
        anticipated_removal: Option<jiff::Timestamp>,
        /**
        A human-readable string with details typically matching what would be
        displayed on the developer console. The message is not guaranteed to be
        unique for a given id (e.g. it may contain additional context on how
        the API was used).

        - <https://wicg.github.io/deprecation-reporting/#dom-deprecationreportbody-message>
        - <https://developer.mozilla.org/en-US/docs/Web/API/DeprecationReport#message>
        */
        message: String,
        /**
        If known, the file which first used the indicated API, or null
        otherwise.

        - <https://wicg.github.io/deprecation-reporting/#dom-deprecationreportbody-sourcefile>
        - <https://developer.mozilla.org/en-US/docs/Web/API/DeprecationReport#sourcefile>
        */
        // WebKit guards sourceFile with !isNull() rather than !isEmpty(), so it can be "":
        // https://github.com/WebKit/WebKit/blob/68717c460405b4499a2c9317aa4be7b2ded8bb80/Source/WebCore/Modules/reporting/DeprecationReportBody.cpp#L68-L69
        #[serde(default, deserialize_with = "empty_string_as_none")]
        source_file: Option<StrippedUrl>,
        /**
        If known, the line number in sourceFile where the indicated API was
        first used, or null otherwise.

        - <https://wicg.github.io/deprecation-reporting/#dom-deprecationreportbody-linenumber>
        - <https://developer.mozilla.org/en-US/docs/Web/API/DeprecationReport#linenumber>
        */
        line_number: Option<u32>,
        /**
        If known, the column number in sourceFile where the indicated API was
        first used, or null otherwise.

        - <https://wicg.github.io/deprecation-reporting/#dom-deprecationreportbody-columnnumber>
        - <https://developer.mozilla.org/en-US/docs/Web/API/DeprecationReport#columnnumber>
        */
        column_number: Option<u32>,
    },
    /**
    Document-Isolation-Policy (DIP) Violation Reports

    DIP violation reports indicate that a subresource request from a document
    with a `Document-Isolation-Policy` or `Document-Isolation-Policy-Report-Only`
    header failed a `Cross-Origin-Resource-Policy` check.

    Specifications & Documentation:
    - <https://wicg.github.io/document-isolation-policy/>

    Browser Implementations:
    - Chromium (content):
      - <https://chromium.googlesource.com/chromium/src/+/65b9e8130b9d85e8140b47d2c46c6138d63d6b63/content/browser/security/dip/document_isolation_policy_reporter.cc>
    - Gecko (Firefox): Not implemented
    - WebKit (Safari):
      - <https://github.com/WebKit/WebKit/blob/68717c460405b4499a2c9317aa4be7b2ded8bb80/Source/WebCore/loader/DocumentIsolationPolicy.cpp>
    */
    Dip {
        /**
        The URL of the blocked resource, stripped for use in reports.
        */
        #[serde(
            default,
            rename = "blockedURL",
            deserialize_with = "empty_string_as_none"
        )]
        blocked_url: Option<StrippedUrl>,
        /**
        The Fetch request destination of the blocked resource (for example,
        `"image"` or `"script"`), when applicable.
        */
        #[serde(default, deserialize_with = "empty_string_as_none")]
        destination: Option<RequestDestination>,
        /**
        Whether the violated DIP policy was enforced (`"enforce"`) or
        report-only (`"reporting"`).
        */
        #[serde(with = "super::disposition::enforce_or_reporting")]
        disposition: Disposition,
        /**
        The kind of DIP violation (currently `"corp"`).
        */
        r#type: CoepViolationType,
    },
    /**
    Document Policy Violation Reports

    Chromium emits `document-policy-violation` reports when a page attempts to
    use a feature disallowed by an active (`Document-Policy`) or report-only
    (`Document-Policy-Report-Only`) Document Policy.

    Specifications & Documentation:
    - <https://w3c.github.io/webappsec-permissions-policy/document-policy.html#reporting>

    Browser Implementations:
    - Chromium (Blink / content):
      - <https://chromium.googlesource.com/chromium/src/+/65b9e8130b9d85e8140b47d2c46c6138d63d6b63/third_party/blink/renderer/core/frame/document_policy_violation_report_body.idl>
      - <https://chromium.googlesource.com/chromium/src/+/65b9e8130b9d85e8140b47d2c46c6138d63d6b63/third_party/blink/renderer/core/frame/document_policy_violation_report_body.cc>
      - <https://chromium.googlesource.com/chromium/src/+/65b9e8130b9d85e8140b47d2c46c6138d63d6b63/content/browser/network/reporting_service_proxy.cc#207>
    - Gecko (Firefox): Not implemented
    - WebKit (Safari): Not implemented
    */
    DocumentPolicyViolation {
        /**
        The Document Policy feature identifier that was violated.

        Chromium sends `"policyId"` in network POST payloads and `"featureId"`
        in `ReportingObserver` objects.
        */
        #[serde(alias = "policyId")]
        feature_id: DocumentPolicyFeature,
        /**
        If known, the file where the violation occurred, or null otherwise.
        */
        #[serde(default, deserialize_with = "empty_string_as_none")]
        source_file: Option<StrippedUrl>,
        /**
        If known, the line number in `sourceFile`, or null otherwise.
        */
        line_number: Option<u32>,
        /**
        If known, the column number in `sourceFile`, or null otherwise.
        */
        column_number: Option<u32>,
        /**
        Whether the violated policy was enforced (`"enforce"`) or report-only
        (`"report"`).
        */
        disposition: Disposition,
        /**
        A human-readable description of the violation, when present.
        */
        message: Option<String>,
    },
    /**
    Integrity Policy Violation Reports

    Integrity violation reports indicate that a document attempted to load a
    resource that violated an active (`Integrity-Policy`) or report-only
    (`Integrity-Policy-Report-Only`) Integrity Policy.

    Specifications & Documentation:
    - <https://w3c.github.io/webappsec-subresource-integrity/#report-violations>
    - <https://w3c.github.io/webappsec-subresource-integrity/#dictdef-integrityviolationreportbody>
    - <https://developer.mozilla.org/en-US/docs/Web/API/IntegrityViolationReport>

    Browser Implementations:
    - Chromium (Blink):
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/integrity_violation_report_body.idl>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/integrity_violation_report_body.h>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/integrity_violation_report_body.cc>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/integrity_policy.cc>
    - Gecko (Firefox):
      - <https://github.com/mozilla-firefox/firefox/blob/5866b3015de8fc803012d8ab800d8c38df1ea5e8/dom/webidl/Reporting.webidl>
      - <https://github.com/mozilla-firefox/firefox/blob/5866b3015de8fc803012d8ab800d8c38df1ea5e8/dom/reporting/IntegrityViolationReportBody.h>
      - <https://github.com/mozilla-firefox/firefox/blob/5866b3015de8fc803012d8ab800d8c38df1ea5e8/dom/reporting/IntegrityViolationReportBody.cpp>
    - WebKit (Safari):
      - <https://github.com/WebKit/WebKit/blob/2ea5b33be7f0ffde238363fa949ca0eb33aa3565/Source/WebCore/Modules/reporting/IntegrityPolicyViolationReportBody.h>
      - <https://github.com/WebKit/WebKit/blob/2ea5b33be7f0ffde238363fa949ca0eb33aa3565/Source/WebCore/Modules/reporting/IntegrityPolicyViolationReportBody.cpp>
    */
    IntegrityViolation {
        /**
        The result of strip URL for use in reports on the global's associated
        Document's URL (for a Window) or the global's URL (for a
        WorkerGlobalScope).

        - <https://w3c.github.io/webappsec-subresource-integrity/#dom-integrityviolationreportbody-documenturl>
        - <https://w3c.github.io/webappsec-subresource-integrity/#report-violations>
        - <https://developer.mozilla.org/en-US/docs/Web/API/IntegrityViolationReport#documenturl>
        */
        #[serde(rename = "documentURL")]
        document_url: StrippedUrl,
        /**
        The result of strip URL for use in reports on request's URL.

        - <https://w3c.github.io/webappsec-subresource-integrity/#dom-integrityviolationreportbody-blockedurl>
        - <https://w3c.github.io/webappsec-subresource-integrity/#report-violations>
        - <https://developer.mozilla.org/en-US/docs/Web/API/IntegrityViolationReport#blockedurl>
        */
        #[serde(rename = "blockedURL")]
        blocked_url: Option<StrippedUrl>,
        /**
        The request's destination.

        - <https://w3c.github.io/webappsec-subresource-integrity/#dom-integrityviolationreportbody-destination>
        - <https://w3c.github.io/webappsec-subresource-integrity/#report-violations>
        - <https://developer.mozilla.org/en-US/docs/Web/API/IntegrityViolationReport#destination>
        */
        destination: Option<RequestDestination>,
        /**
        `false` if the policy was enforced (`Integrity-Policy`), or `true` if
        the violation was only reported (`Integrity-Policy-Report-Only`).

        - <https://w3c.github.io/webappsec-subresource-integrity/#dom-integrityviolationreportbody-reportonly>
        - <https://w3c.github.io/webappsec-subresource-integrity/#report-violations>
        - <https://developer.mozilla.org/en-US/docs/Web/API/IntegrityViolationReport#reportonly>
        */
        report_only: bool,
    },
    /**
    Intervention Reports

    Intervention reports indicate that a user agent has decided not to honor a
    request made by the application (e.g. for security, performance or user
    annoyance reasons).

    Specifications & Documentation:
    - <https://wicg.github.io/intervention-reporting/#intervention-report>
    - <https://wicg.github.io/intervention-reporting/#interventionreportbody>
    - <https://developer.mozilla.org/en-US/docs/Web/API/InterventionReport>
    - <https://web.dev/articles/reportingobserver>

    Browser Implementations:
    - Chromium (Blink):
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/intervention_report_body.idl>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/intervention_report_body.h>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/intervention_report_body.cc>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/intervention.cc>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/location_report_body.h>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/location_report_body.cc>
    - Gecko (Firefox): Not implemented
    - WebKit (Safari): Not implemented
    */
    Intervention {
        /**
        an implementation-defined string identifying the specific intervention
        that occurred. This string can be used for grouping and counting
        related reports.

        - <https://wicg.github.io/intervention-reporting/#dom-interventionreportbody-id>
        - <https://wicg.github.io/intervention-reporting/#interventionreportbody-id>
        - <https://developer.mozilla.org/en-US/docs/Web/API/InterventionReport#id>
        */
        id: String,
        /**
        A human-readable string with details typically matching what would be
        displayed on the developer console. The message is not guaranteed to be
        unique for a given id (e.g. it may contain additional context on what
        led to the intervention).

        - <https://wicg.github.io/intervention-reporting/#dom-interventionreportbody-message>
        - <https://wicg.github.io/intervention-reporting/#interventionreportbody-message>
        - <https://developer.mozilla.org/en-US/docs/Web/API/InterventionReport#message>
        */
        message: String,
        /**
        If known, the file which first used the indicated API, or null
        otherwise.

        - <https://wicg.github.io/intervention-reporting/#dom-interventionreportbody-sourcefile>
        - <https://wicg.github.io/intervention-reporting/#interventionreportbody-sourcefile>
        - <https://developer.mozilla.org/en-US/docs/Web/API/InterventionReport#sourcefile>
        */
        source_file: Option<StrippedUrl>,
        /**
        If known, the line number in sourceFile of the offending behavior
        (which prompted the intervention), or null otherwise.

        - <https://wicg.github.io/intervention-reporting/#dom-interventionreportbody-linenumber>
        - <https://wicg.github.io/intervention-reporting/#interventionreportbody-linenumber>
        - <https://developer.mozilla.org/en-US/docs/Web/API/InterventionReport#linenumber>
        */
        line_number: Option<u32>,
        /**
        If known, the column number in sourceFile of the offending behavior
        (which prompted the intervention), or null otherwise.

        - <https://wicg.github.io/intervention-reporting/#dom-interventionreportbody-columnnumber>
        - <https://wicg.github.io/intervention-reporting/#interventionreportbody-columnnumber>
        - <https://developer.mozilla.org/en-US/docs/Web/API/InterventionReport#columnnumber>
        */
        column_number: Option<u32>,
    },
    /**
    Network Error Logging Reports

    Network error reports indicate that a network request failed (or succeeded,
    when `success_fraction` is configured) under an active Network Error
    Logging (NEL) policy.

    Specifications & Documentation:
    - <https://w3c.github.io/network-error-logging/#generate-a-network-error-report>
    - <https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Network_Error_Logging>

    Browser Implementations:
    - Chromium (Blink / net):
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/net/network_error_logging/network_error_logging_service.cc>
    - Gecko (Firefox): Not implemented
    - WebKit (Safari): Not implemented
    */
    NetworkError {
        /**
        The sampling rate applied to this request.

        - <https://w3c.github.io/network-error-logging/#generate-a-network-error-report>
        - <https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Network_Error_Logging#error_reports>
        */
        #[serde(rename = "sampling_fraction")]
        sampling_fraction: f64,
        /**
        The elapsed number of milliseconds between the start of the resource
        fetch and when it was completed or aborted by the user agent.

        - <https://w3c.github.io/network-error-logging/#generate-a-network-error-report>
        - <https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Network_Error_Logging#error_reports>
        */
        #[serde(rename = "elapsed_time")]
        elapsed_time: Option<u64>,
        /**
        If request failed, the phase of its network error. If request
        succeeded, "application".

        - <https://w3c.github.io/network-error-logging/#dfn-type-phase>
        - <https://w3c.github.io/network-error-logging/#generate-a-network-error-report>
        - <https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Network_Error_Logging#error_reports>
        */
        phase: NetworkErrorPhase,
        /**
        If request failed, the type of its network error. If request succeeded,
        "ok".

        - <https://w3c.github.io/network-error-logging/#dfn-types>
        - <https://w3c.github.io/network-error-logging/#generate-a-network-error-report>
        - <https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Network_Error_Logging#error_reports>
        */
        #[serde(rename = "type")]
        r#type: NetworkErrorType,
        /**
        The IP address of the server to which the user agent sent the request,
        if available.

        - <https://w3c.github.io/network-error-logging/#generate-a-network-error-report>
        - <https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Network_Error_Logging#error_reports>
        */
        #[serde(
            rename = "server_ip",
            default,
            deserialize_with = "empty_string_as_none"
        )]
        server_ip: Option<IpAddr>,
        /**
        The network protocol used to fetch the resource as identified by the
        ALPN Protocol ID, if available.

        - <https://w3c.github.io/network-error-logging/#generate-a-network-error-report>
        - <https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Network_Error_Logging#error_reports>
        */
        #[serde(default, deserialize_with = "empty_string_as_none")]
        protocol: Option<NetworkErrorProtocol>,
        /**
        request's referrer, as determined by the referrer policy associated with
        its client.

        - <https://w3c.github.io/network-error-logging/#generate-a-network-error-report>
        - <https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Network_Error_Logging#error_reports>
        */
        #[serde(default, deserialize_with = "empty_string_as_none")]
        referrer: Option<StrippedUrl>,
        /**
        request's request method.

        - <https://w3c.github.io/network-error-logging/#generate-a-network-error-report>
        - <https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Network_Error_Logging#error_reports>
        */
        method: Option<HttpMethod>,
        /**
        The status code of the HTTP response, if available. Otherwise, 0.

        - <https://w3c.github.io/network-error-logging/#generate-a-network-error-report>
        - <https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Network_Error_Logging#error_reports>
        */
        #[serde(rename = "status_code")]
        status_code: Option<u16>,
    },
    /**
    Declarative Performance Observer Reports

    Experimental Chromium report type (`Performance-Observer` header, Origin
    Trial through M161). Because individual entry shapes are still evolving,
    `entries` is kept as raw JSON values.

    Browser Implementations:
    - Chromium (content):
      - <https://chromium.googlesource.com/chromium/src/+/65b9e8130b9d85e8140b47d2c46c6138d63d6b63/content/browser/declarative_performance_observer/declarative_performance_observer.cc>
    - Gecko (Firefox): Not implemented
    - WebKit (Safari): Not implemented
    */
    PerformanceObserver {
        /**
        Buffered performance entries (such as `navigation`, `visibility-state`,
        `mark`, `largest-contentful-paint`, and `session-end`).
        */
        entries: Vec<serde_json::Value>,
    },
    /**
    Permissions Policy Violation Reports

    Permissions policy violation reports indicate that some behavior of the
    Document has violated a permissions policy.

    Specifications & Documentation:
    - <https://w3c.github.io/webappsec-permissions-policy/#reporting>
    - <https://w3c.github.io/webappsec-permissions-policy/#permissionspolicyviolationreportbody>
    - <https://developer.mozilla.org/en-US/docs/Web/API/PermissionsPolicyViolationReport>

    Browser Implementations:
    - Chromium (Blink):
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/permissions_policy_violation_report_body.idl>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/permissions_policy_violation_report_body.h>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/permissions_policy_violation_report_body.cc>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/location_report_body.h>
      - <https://chromium.googlesource.com/chromium/src/+/989bfb21678bad41c86612a54df922726246ecd7/third_party/blink/renderer/core/frame/location_report_body.cc>
    - Gecko (Firefox):
      - <https://github.com/mozilla-firefox/firefox/blob/76881a5ec75f46263b00a2feb9d2d513c922b342/dom/reporting/PermissionsPolicyViolationReportBody.h>
      - <https://github.com/mozilla-firefox/firefox/blob/76881a5ec75f46263b00a2feb9d2d513c922b342/dom/reporting/PermissionsPolicyViolationReportBody.cpp>
    - WebKit (Safari): Not implemented
    */
    PermissionsPolicyViolation {
        /**
        The string identifying the policy-controlled feature whose policy has
        been violated. This string can be used for grouping and counting
        related reports.

        - <https://w3c.github.io/webappsec-permissions-policy/#dom-permissionspolicyviolationreportbody-featureid>
        - <https://developer.mozilla.org/en-US/docs/Web/API/PermissionsPolicyViolationReport#featureid>
        */
        #[serde(alias = "policyId")]
        feature_id: PermissionsPolicyFeature,
        /**
        If known, the file where the violation occured, or null otherwise.

        - <https://w3c.github.io/webappsec-permissions-policy/#dom-permissionspolicyviolationreportbody-sourcefile>
        - <https://developer.mozilla.org/en-US/docs/Web/API/PermissionsPolicyViolationReport#sourcefile>
        */
        source_file: Option<StrippedUrl>,
        /**
        If known, the line number in sourceFile where the violation occured, or
        null otherwise.

        - <https://w3c.github.io/webappsec-permissions-policy/#dom-permissionspolicyviolationreportbody-linenumber>
        - <https://developer.mozilla.org/en-US/docs/Web/API/PermissionsPolicyViolationReport#linenumber>
        */
        line_number: Option<u32>,
        /**
        If known, the column number in sourceFile where the violation occured,
        or null otherwise.

        - <https://w3c.github.io/webappsec-permissions-policy/#dom-permissionspolicyviolationreportbody-columnnumber>
        - <https://developer.mozilla.org/en-US/docs/Web/API/PermissionsPolicyViolationReport#columnnumber>
        */
        column_number: Option<u32>,
        /**
        A string indicating whether the violated permissions policy was enforced
        in this case. disposition will be set to "enforce" if the policy was
        enforced, or "report" if the violation resulted only in this report
        being generated (with no further action taken by the user agent in
        response to the violation).

        - <https://w3c.github.io/webappsec-permissions-policy/#dom-permissionspolicyviolationreportbody-disposition>
        - <https://developer.mozilla.org/en-US/docs/Web/API/PermissionsPolicyViolationReport#disposition>
        */
        disposition: Disposition,
        /**
        For reports of potential violations, which can be attributed to a
        specific <iframe> element, the value of the allow attribute of that
        element, or omitted otherwise.

        - <https://w3c.github.io/webappsec-permissions-policy/#dom-permissionspolicyviolationreportbody-allowattribute>
        */
        allow_attribute: Option<String>,
        /**
        For reports of potential violations, which can be attributed to a
        specific <iframe> element, the value of the src attribute of that
        element, or omitted otherwise.

        - <https://w3c.github.io/webappsec-permissions-policy/#dom-permissionspolicyviolationreportbody-srcattribute>
        */
        src_attribute: Option<String>,
        /**
        A string containing a human-readable description of the violation
        (Blink extension, not in the W3C specification).

        - <https://developer.mozilla.org/en-US/docs/Web/API/PermissionsPolicyViolationReport#message>
        */
        message: Option<String>,
    },
    /**
    Potential Permissions Policy Violation Reports

    Chromium emits `potential-permissions-policy-violation` reports when an
    `<iframe>`'s `allow` attribute or similar configuration would violate a
    `Permissions-Policy` header even before a feature call fails.

    Specifications & Documentation:
    - <https://w3c.github.io/webappsec-permissions-policy/#reporting>

    Browser Implementations:
    - Chromium (Blink):
      - <https://chromium.googlesource.com/chromium/src/+/65b9e8130b9d85e8140b47d2c46c6138d63d6b63/third_party/blink/renderer/core/frame/local_dom_window.cc#L714-L746>
    - Gecko (Firefox): Not implemented
    - WebKit (Safari): Not implemented
    */
    PotentialPermissionsPolicyViolation {
        /**
        The string identifying the policy-controlled feature whose policy would
        be violated.
        */
        #[serde(alias = "policyId")]
        feature_id: PermissionsPolicyFeature,
        /**
        If known, the file where the potential violation occurred, or null
        otherwise.
        */
        #[serde(default, deserialize_with = "empty_string_as_none")]
        source_file: Option<StrippedUrl>,
        /**
        If known, the line number in `sourceFile`, or null otherwise.
        */
        line_number: Option<u32>,
        /**
        If known, the column number in `sourceFile`, or null otherwise.
        */
        column_number: Option<u32>,
        /**
        Whether the policy was enforced (`"enforce"`) or report-only (`"report"`).
        */
        disposition: Disposition,
        /**
        The value of the offending `<iframe>`'s `allow` attribute, when
        applicable.
        */
        allow_attribute: Option<String>,
        /**
        The value of the offending `<iframe>`'s `src` attribute, when
        applicable.
        */
        src_attribute: Option<String>,
        /**
        A human-readable description of the potential violation (Blink
        extension).
        */
        message: Option<String>,
    },
    #[serde(untagged)]
    UnknownViolation {
        r#type: String,
        body: serde_json::Value,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use url::Url;

    #[test]
    fn test_deserialize_connection_allowlist_report() {
        let json = json!({
            "type": "connection-allowlist",
            "body": {
                "url": "https://happen-land-comp-basically.trycloudflare.com/",
                "connection": "https://www.gstatic.com/devrel-devsite/prod/v097103d8ccd7b257790809ea4cc5e5fee6daa6e24890a4af388296e58364bc31/chrome/images/lockup.svg",
                "allowlist": ["https://happen-land-comp-basically.trycloudflare.com/*"],
                "disposition": "report"
            }
        });

        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::ConnectionAllowlist {
                url: Some(StrippedUrl::Url(
                    Url::parse("https://happen-land-comp-basically.trycloudflare.com/").unwrap()
                )),
                connection: ConnectionAllowlistConnection::Url(StrippedUrl::Url(
                    Url::parse(
                        "https://www.gstatic.com/devrel-devsite/prod/v097103d8ccd7b257790809ea4cc5e5fee6daa6e24890a4af388296e58364bc31/chrome/images/lockup.svg"
                    )
                    .unwrap()
                )),
                allowlist: Some(vec![
                    "https://happen-land-comp-basically.trycloudflare.com/*"
                        .to_string(),
                ]),
                disposition: Disposition::Report,
            }
        );
    }

    #[test]
    fn test_deserialize_crash_report() {
        let json = json!({
            "type": "crash",
            "body": {
                "reason": "unresponsive",
                "stack": "Website owner has not opted in for JS call stacks in crash reports.",
                "is_top_level": true,
                "visibility_state": "visible",
                "crash_report_api": {
                    "crash_data_1": "0001",
                    "crash_data_2": "0002"
                }
            }
        });

        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::Crash {
                reason: Some(CrashReason::Unresponsive),
                stack: Some(
                    "Website owner has not opted in for JS call stacks in crash reports."
                        .to_string()
                ),
                is_top_level: Some(true),
                visibility_state: Some(DocumentVisibilityState::Visible),
                crash_report_api: Some(BTreeMap::from([
                    ("crash_data_1".to_string(), "0001".to_string()),
                    ("crash_data_2".to_string(), "0002".to_string()),
                ])),
            }
        );
    }

    #[test]
    fn test_deserialize_csp_violation_report() {
        let json = json!({
            "type": "csp-violation",
            "body": {
                "documentURL": "https://happen-land-comp-basically.trycloudflare.com/",
                "referrer": "https://example.com/",
                "blockedURL": "data",
                "effectiveDirective": "img-src",
                "originalPolicy": "img-src 'self' https://www.gstatic.com; report-to default",
                "sourceFile": "https://happen-land-comp-basically.trycloudflare.com/assets/index-BIAicTOC.js",
                "sample": "console.log('violation')",
                "disposition": "enforce",
                "statusCode": 200,
                "lineNumber": 3,
                "columnNumber": 1
            }
        });

        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::CspViolation {
                document_url: StrippedUrl::Url(
                    Url::parse("https://happen-land-comp-basically.trycloudflare.com/").unwrap()
                ),
                referrer: Some(StrippedUrl::Url(
                    Url::parse("https://example.com/").unwrap()
                )),
                blocked_url: Some(BlockedUrl::Url(StrippedUrl::Scheme("data".to_string()))),
                effective_directive: CspDirective::ImgSrc,
                original_policy: "img-src 'self' https://www.gstatic.com; report-to default"
                    .to_string(),
                source_file: Some(Box::new(StrippedUrl::Url(
                    Url::parse(
                        "https://happen-land-comp-basically.trycloudflare.com/assets/index-BIAicTOC.js"
                    )
                    .unwrap()
                ))),
                sample: Some("console.log('violation')".to_string()),
                disposition: Disposition::Enforce,
                status_code: 200,
                line_number: Some(3),
                column_number: Some(1),
            }
        );
    }

    #[test]
    fn test_deserialize_deprecation_report() {
        let json = json!({
            "type": "deprecation",
            "body": {
                "id": "UnloadHandler",
                "anticipatedRemoval": "2027-01-01T00:00:00Z",
                "message": "Unload event listeners are deprecated and will be removed.",
                "sourceFile": "https://happen-land-comp-basically.trycloudflare.com/assets/index-BIAicTOC.js",
                "lineNumber": 10,
                "columnNumber": 1
            }
        });

        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::Deprecation {
                id: "UnloadHandler".to_string(),
                anticipated_removal: Some("2027-01-01T00:00:00Z".parse().unwrap()),
                message: "Unload event listeners are deprecated and will be removed.".to_string(),
                source_file: Some(StrippedUrl::Url(
                    Url::parse(
                        "https://happen-land-comp-basically.trycloudflare.com/assets/index-BIAicTOC.js"
                    )
                    .unwrap()
                )),
                line_number: Some(10),
                column_number: Some(1),
            }
        );
    }

    #[test]
    fn test_deserialize_intervention_report() {
        let json = json!({
            "type": "intervention",
            "body": {
                "id": "NavigatorVibrate",
                "message": "Blocked call to navigator.vibrate because user hasn't tapped on the frame or any embedded frame yet: https://www.chromestatus.com/feature/5644273861001216.",
                "sourceFile": "https://vote-obtaining-ranking-crops.trycloudflare.com/assets/index-CE9nXpMU.js",
                "lineNumber": 17,
                "columnNumber": 11
            }
        });

        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::Intervention {
                id: "NavigatorVibrate".to_string(),
                message: "Blocked call to navigator.vibrate because user hasn't tapped on the frame or any embedded frame yet: https://www.chromestatus.com/feature/5644273861001216."
                    .to_string(),
                source_file: Some(StrippedUrl::Url(
                    Url::parse(
                        "https://vote-obtaining-ranking-crops.trycloudflare.com/assets/index-CE9nXpMU.js"
                    )
                    .unwrap()
                )),
                line_number: Some(17),
                column_number: Some(11),
            }
        );
    }

    #[test]
    fn test_deserialize_network_error_report() {
        let json = json!({
            "type": "network-error",
            "body": {
                "sampling_fraction": 1.0,
                "elapsed_time": 106,
                "phase": "application",
                "type": "http.error",
                "server_ip": "104.16.231.132",
                "protocol": "h2",
                "referrer": "https://brunswick-front-manufacturer-youth.trycloudflare.com/",
                "method": "GET",
                "status_code": 404
            }
        });

        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::NetworkError {
                sampling_fraction: 1.0,
                elapsed_time: Some(106),
                phase: NetworkErrorPhase::Application,
                r#type: NetworkErrorType::HttpError,
                server_ip: Some("104.16.231.132".parse().unwrap()),
                protocol: Some(NetworkErrorProtocol::H2),
                referrer: Some(StrippedUrl::Url(
                    Url::parse("https://brunswick-front-manufacturer-youth.trycloudflare.com/")
                        .unwrap()
                )),
                method: Some(HttpMethod::Get),
                status_code: Some(404),
            }
        );
    }

    #[test]
    fn test_deserialize_permissions_policy_violation_report() {
        let json = json!({
            "type": "permissions-policy-violation",
            "body": {
                "featureId": "geolocation",
                "sourceFile": "https://happen-land-comp-basically.trycloudflare.com/assets/index-BIAicTOC.js",
                "lineNumber": 44,
                "columnNumber": 29,
                "disposition": "enforce",
                "allowAttribute": "geolocation 'none'",
                "srcAttribute": "https://example.com/embed.html",
                "message": "Permissions policy violation: geolocation is not allowed in this document."
            }
        });

        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::PermissionsPolicyViolation {
                feature_id: PermissionsPolicyFeature::Geolocation,
                source_file: Some(StrippedUrl::Url(
                    Url::parse(
                        "https://happen-land-comp-basically.trycloudflare.com/assets/index-BIAicTOC.js"
                    )
                    .unwrap()
                )),
                line_number: Some(44),
                column_number: Some(29),
                disposition: Disposition::Enforce,
                allow_attribute: Some("geolocation 'none'".to_string()),
                src_attribute: Some("https://example.com/embed.html".to_string()),
                message: Some(
                    "Permissions policy violation: geolocation is not allowed in this document."
                        .to_string()
                ),
            }
        );
    }

    #[test]
    fn test_deserialize_integrity_violation_report() {
        let json = json!({
            "type": "integrity-violation",
            "body": {
                "documentURL": "https://swing-sega-logs-hero.trycloudflare.com/",
                "blockedURL": "https://swing-sega-logs-hero.trycloudflare.com/assets/index-BENx6feT.js",
                "destination": "script",
                "reportOnly": true
            }
        });

        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::IntegrityViolation {
                document_url: StrippedUrl::Url(
                    Url::parse("https://swing-sega-logs-hero.trycloudflare.com/").unwrap()
                ),
                blocked_url: Some(StrippedUrl::Url(
                    Url::parse(
                        "https://swing-sega-logs-hero.trycloudflare.com/assets/index-BENx6feT.js"
                    )
                    .unwrap()
                )),
                destination: Some(RequestDestination::Script),
                report_only: true,
            }
        );
    }

    #[test]
    fn test_deserialize_coep_report() {
        let json = json!({
            "type": "coep",
            "body": {
                "blockedURL": "https://ichef.bbci.co.uk/ace/standard/480/cpsprodpb/f7aa/live/4587b770-f978-11f1-857b-116d6e26972c.jpg.webp",
                "destination": "image",
                "disposition": "enforce",
                "type": "corp"
            }
        });

        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::Coep {
                blocked_url: Some(StrippedUrl::Url(
                    Url::parse(
                        "https://ichef.bbci.co.uk/ace/standard/480/cpsprodpb/f7aa/live/4587b770-f978-11f1-857b-116d6e26972c.jpg.webp"
                    )
                    .unwrap()
                )),
                destination: Some(RequestDestination::Other("image".to_string())),
                disposition: Disposition::Enforce,
                r#type: CoepViolationType::Corp,
            }
        );
    }

    #[test]
    fn test_deserialize_coop_report() {
        let json = json!({
            "type": "coop",
            "body": {
                "disposition": "reporting",
                "effectivePolicy": "same-origin-plus-coep",
                "nextResponseURL": "https://www.bbc.co.uk/",
                "type": "navigation-from-response"
            }
        });

        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::Coop {
                disposition: Disposition::Report,
                effective_policy: CoopPolicy::SameOriginPlusCoep,
                next_response_url: Some(StrippedUrl::Url(
                    Url::parse("https://www.bbc.co.uk/").unwrap()
                )),
                previous_response_url: None,
                referrer: None,
                r#type: CoopViolationType::NavigationFromResponse,
                property: None,
                source_file: None,
                line_number: None,
                column_number: None,
                opener_url: None,
                openee_url: None,
                initial_popup_url: None,
                other_document_url: None,
            }
        );
    }

    #[test]
    fn test_deserialize_coop_access_report() {
        let json = json!({
            "type": "coop",
            "body": {
                "disposition": "reporting",
                "effectivePolicy": "same-origin-plus-coep",
                "type": "access-from-coop-page-to-openee",
                "property": "closed",
                "sourceFile": "https://example.com/app.js",
                "lineNumber": 12,
                "columnNumber": 4,
                "openeeURL": "https://example.com/popup",
                "initialPopupURL": "https://example.com/start"
            }
        });

        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::Coop {
                disposition: Disposition::Report,
                effective_policy: CoopPolicy::SameOriginPlusCoep,
                next_response_url: None,
                previous_response_url: None,
                referrer: None,
                r#type: CoopViolationType::AccessFromCoopPageToOpenee,
                property: Some("closed".to_string()),
                source_file: Some(StrippedUrl::Url(
                    Url::parse("https://example.com/app.js").unwrap()
                )),
                line_number: Some(12),
                column_number: Some(4),
                opener_url: None,
                openee_url: Some(StrippedUrl::Url(
                    Url::parse("https://example.com/popup").unwrap()
                )),
                initial_popup_url: Some(StrippedUrl::Url(
                    Url::parse("https://example.com/start").unwrap()
                )),
                other_document_url: None,
            }
        );
    }

    #[test]
    fn test_deserialize_empty_strings_as_none() {
        let csp = json!({
            "type": "csp-violation",
            "body": {
                "documentURL": "https://example.com/",
                "referrer": "",
                "blockedURL": "",
                "effectiveDirective": "script-src",
                "originalPolicy": "script-src 'self'",
                "sourceFile": "",
                "sample": "",
                "disposition": "enforce",
                "statusCode": 200
            }
        });
        let csp_body: ReportBody = serde_json::from_value(csp).unwrap();
        assert!(matches!(
            csp_body,
            ReportBody::CspViolation {
                referrer: None,
                blocked_url: None,
                source_file: None,
                sample: None,
                ..
            }
        ));

        let deprecation = json!({
            "type": "deprecation",
            "body": {
                "id": "UnloadHandler",
                "message": "Unload event listeners are deprecated.",
                "sourceFile": ""
            }
        });
        let deprecation_body: ReportBody = serde_json::from_value(deprecation).unwrap();
        assert!(matches!(
            deprecation_body,
            ReportBody::Deprecation {
                source_file: None,
                ..
            }
        ));
    }

    #[test]
    fn test_deserialize_deprecation_date_only_anticipated_removal() {
        let json = json!({
            "type": "deprecation",
            "body": {
                "id": "UnloadHandler",
                "anticipatedRemoval": "2027-01-01",
                "message": "Unload event listeners are deprecated."
            }
        });
        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::Deprecation {
                id: "UnloadHandler".to_string(),
                anticipated_removal: Some("2027-01-01T00:00:00Z".parse().unwrap()),
                message: "Unload event listeners are deprecated.".to_string(),
                source_file: None,
                line_number: None,
                column_number: None,
            }
        );
    }

    #[test]
    fn test_deserialize_dip_report() {
        let json = json!({
            "type": "dip",
            "body": {
                "blockedURL": "https://ichef.bbci.co.uk/ace/standard/480/cpsprodpb/f7aa/live/4587b770-f978-11f1-857b-116d6e26972c.jpg.webp",
                "destination": "image",
                "disposition": "reporting",
                "type": "corp"
            }
        });
        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::Dip {
                blocked_url: Some(StrippedUrl::Url(
                    Url::parse(
                        "https://ichef.bbci.co.uk/ace/standard/480/cpsprodpb/f7aa/live/4587b770-f978-11f1-857b-116d6e26972c.jpg.webp"
                    )
                    .unwrap()
                )),
                destination: Some(RequestDestination::Other("image".to_string())),
                disposition: Disposition::Report,
                r#type: CoepViolationType::Corp,
            }
        );
    }

    #[test]
    fn test_deserialize_potential_permissions_policy_violation_report() {
        let json = json!({
            "type": "potential-permissions-policy-violation",
            "body": {
                "allowAttribute": "geolocation *",
                "disposition": "enforce",
                "message": "Potential permissions policy violation: geolocation is not allowed in this document.",
                "policyId": "geolocation",
                "srcAttribute": "https://example.com/"
            }
        });
        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::PotentialPermissionsPolicyViolation {
                feature_id: PermissionsPolicyFeature::Geolocation,
                source_file: None,
                line_number: None,
                column_number: None,
                disposition: Disposition::Enforce,
                allow_attribute: Some("geolocation *".to_string()),
                src_attribute: Some("https://example.com/".to_string()),
                message: Some(
                    "Potential permissions policy violation: geolocation is not allowed in this document."
                        .to_string()
                ),
            }
        );
    }

    #[test]
    fn test_deserialize_csp_hash_report() {
        let json = json!({
            "type": "csp-hash",
            "body": {
                "destination": "script",
                "documentURL": "https://aspects-gives-trustees-zones.trycloudflare.com/",
                "hash": "sha256-V+IwSPiGaky+rfQm4qRZUEwnC8GfBIylb7aNJio7Up4=",
                "subresourceURL": "https://aspects-gives-trustees-zones.trycloudflare.com/assets/index-B6y0sPGk.js",
                "type": "subresource"
            }
        });
        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::CspHash {
                document_url: Some(StrippedUrl::Url(
                    Url::parse("https://aspects-gives-trustees-zones.trycloudflare.com/").unwrap()
                )),
                subresource_url: Some(StrippedUrl::Url(
                    Url::parse(
                        "https://aspects-gives-trustees-zones.trycloudflare.com/assets/index-B6y0sPGk.js"
                    )
                    .unwrap()
                )),
                hash: Some("sha256-V+IwSPiGaky+rfQm4qRZUEwnC8GfBIylb7aNJio7Up4=".to_string()),
                r#type: Some(CspHashReportType::Subresource),
                destination: Some(RequestDestination::Script),
            }
        );
    }

    #[test]
    fn test_deserialize_document_policy_violation_report() {
        let json = json!({
            "type": "document-policy-violation",
            "body": {
                "columnNumber": 2,
                "disposition": "enforce",
                "lineNumber": 50,
                "message": "Document policy violation: js-profiling is not allowed in this document.",
                "policyId": "js-profiling",
                "sourceFile": "https://zoo-consulting-chat-invite.trycloudflare.com/assets/index-DPJ__-S5.js"
            }
        });
        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert_eq!(
            report_body,
            ReportBody::DocumentPolicyViolation {
                feature_id: DocumentPolicyFeature::JsProfiling,
                source_file: Some(StrippedUrl::Url(
                    Url::parse(
                        "https://zoo-consulting-chat-invite.trycloudflare.com/assets/index-DPJ__-S5.js"
                    )
                    .unwrap()
                )),
                line_number: Some(50),
                column_number: Some(2),
                disposition: Disposition::Enforce,
                message: Some(
                    "Document policy violation: js-profiling is not allowed in this document."
                        .to_string()
                ),
            }
        );
    }

    #[test]
    fn test_deserialize_performance_observer_report() {
        let json = json!({
            "type": "performance-observer",
            "body": {
                "entries": [
                    {
                        "duration": 0,
                        "entryType": "mark",
                        "name": "site-with-violations-mark",
                        "startTime": 81.5
                    }
                ]
            }
        });
        let report_body: ReportBody = serde_json::from_value(json).unwrap();
        assert!(matches!(
            report_body,
            ReportBody::PerformanceObserver { entries } if entries.len() == 1
        ));
    }
}
