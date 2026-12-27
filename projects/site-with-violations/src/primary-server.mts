import * as http from "node:http";
import * as path from "node:path";
import { fileURLToPath } from "node:url";
import { type HeadersMap, serveStaticFile } from "./static.mts";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const PRIMARY_DIR = path.resolve(__dirname, "..", "public", "primary");

const REPORT_COLLECTOR_URL = new URL("http://localhost:4174");
const DEFAULT_REPORTING_ENDPOINT = 'default="/reports"';
const NEL_HEADER = JSON.stringify({
	report_to: "nel",
	max_age: 600,
	success_fraction: 1,
	failure_fraction: 1,
});
const REPORT_TO_HEADER = JSON.stringify({
	group: "nel",
	max_age: 600,
	endpoints: [{ url: "/reports" }],
});

const ROUTE_HEADERS: Record<string, (crossOriginUrl: string) => HeadersMap> = {
	"/": () => ({
		"Cross-Origin-Opener-Policy-Report-Only":
			'same-origin; report-to="default"',
		"Performance-Observer":
			'report-to="default", entry-types=("navigation" "mark" "visibility-state" "largest-contentful-paint"), include-user-timing=("site-with-violations-mark"), capture-early-failures=?1',
	}),
	"/tests/csp-violation.html": () => ({
		"Content-Security-Policy": "img-src 'none'; report-to default",
		"Content-Security-Policy-Report-Only":
			"script-src 'self'; connect-src 'none'; report-to default",
	}),
	"/tests/csp-hash.html": (crossOriginUrl) => ({
		"Content-Security-Policy-Report-Only": `script-src 'self' ${crossOriginUrl} 'report-sha256'; report-to default`,
	}),
	"/tests/integrity-violation-report.html": () => ({
		"Integrity-Policy-Report-Only":
			"blocked-destinations=(script style), endpoints=(default)",
	}),
	"/tests/integrity-violation-enforce.html": () => ({
		"Integrity-Policy":
			"blocked-destinations=(script style), endpoints=(default)",
	}),
	"/tests/coep-corp.html": () => ({
		"Cross-Origin-Embedder-Policy": 'require-corp; report-to="default"',
		"Cross-Origin-Embedder-Policy-Report-Only":
			'require-corp; report-to="default"',
	}),
	"/tests/coep-navigation.html": () => ({
		"Cross-Origin-Embedder-Policy": 'require-corp; report-to="default"',
		"Cross-Origin-Embedder-Policy-Report-Only":
			'require-corp; report-to="default"',
	}),
	"/tests/coep-no-coep.html": () => ({
		"Cross-Origin-Resource-Policy": "cross-origin",
	}),
	"/tests/coep-worker.html": () => ({
		"Cross-Origin-Embedder-Policy": 'require-corp; report-to="default"',
		"Cross-Origin-Embedder-Policy-Report-Only":
			'require-corp; report-to="default"',
	}),
	"/tests/dip-report.html": () => ({
		"Document-Isolation-Policy-Report-Only":
			'isolate-and-require-corp; report-to="default"',
	}),
	"/tests/dip-enforce.html": () => ({
		"Document-Isolation-Policy":
			'isolate-and-require-corp; report-to="default"',
	}),
	"/tests/connection-allowlist-report.html": () => ({
		"Connection-Allowlist-Report-Only": "(response-origin); report-to=default",
	}),
	"/tests/connection-allowlist-enforce.html": () => ({
		"Connection-Allowlist": "(response-origin); report-to=default",
	}),
	"/tests/document-policy-enforce.html": () => ({
		"Document-Policy": "js-profiling=?0;report-to=default",
	}),
	"/tests/document-policy-report.html": () => ({
		"Document-Policy": "js-profiling",
		"Document-Policy-Report-Only": "js-profiling=?0;report-to=default",
	}),
	"/tests/permissions-policy.html": () => ({
		"Permissions-Policy": "unload=(), geolocation=(); report-to=default",
	}),
	"/tests/potential-permissions-policy.html": () => ({
		"Permissions-Policy": "geolocation=(); report-to=default",
	}),
	"/tests/coop-enforce.html": () => ({
		"Cross-Origin-Opener-Policy": 'same-origin; report-to="default"',
	}),
};

function proxyReports(
	req: http.IncomingMessage,
	res: http.ServerResponse,
): void {
	const headers: http.OutgoingHttpHeaders = { ...req.headers };
	headers.host = REPORT_COLLECTOR_URL.host;

	const upstream = http.request(
		{
			protocol: REPORT_COLLECTOR_URL.protocol,
			hostname: REPORT_COLLECTOR_URL.hostname,
			port: REPORT_COLLECTOR_URL.port || 80,
			path: req.url,
			method: req.method,
			headers,
		},
		(upstreamRes) => {
			res.writeHead(upstreamRes.statusCode ?? 502, upstreamRes.headers);
			upstreamRes.pipe(res);
		},
	);

	upstream.on("error", (err) => {
		console.error("Failed to proxy /reports:", err.message);
		if (!res.headersSent) {
			res.writeHead(502, { "Content-Type": "text/plain; charset=utf-8" });
			res.end("report collector unavailable\n");
		}
	});

	req.pipe(upstream);
}

export function createPrimaryServer(
	getCrossOriginUrl: () => string,
): http.Server {
	return http.createServer(async (req, res) => {
		const { pathname } = new URL(req.url ?? "/", "http://localhost");
		const crossOriginUrl = getCrossOriginUrl();

		res.setHeader("Reporting-Endpoints", DEFAULT_REPORTING_ENDPOINT);
		res.setHeader("NEL", NEL_HEADER);
		res.setHeader("Report-To", REPORT_TO_HEADER);

		if (pathname === "/reports") {
			proxyReports(req, res);
			return;
		}

		const targetPath = pathname === "/" ? "/index.html" : pathname;
		const extraHeaders = ROUTE_HEADERS[pathname];
		await serveStaticFile(res, PRIMARY_DIR, targetPath, {
			transformText: (text) =>
				text.replaceAll("{{CROSS_ORIGIN_URL}}", crossOriginUrl),
			extraHeaders: extraHeaders ? extraHeaders(crossOriginUrl) : undefined,
		});
	});
}
