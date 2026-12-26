import type { Connect } from "vite";
import { defineConfig } from "vite";

const noCoepMiddleware: Connect.NextHandleFunction = (req, res, next) => {
	if (req.url === "/no-coep.html") {
		res.removeHeader("Cross-Origin-Embedder-Policy");
		res.removeHeader("Cross-Origin-Embedder-Policy-Report-Only");
		res.setHeader("Cross-Origin-Resource-Policy", "cross-origin");
		res.setHeader("Content-Type", "text/html; charset=utf-8");
		res.end("<!DOCTYPE html><title>no-coep</title><p>no COEP</p>");
		return;
	}
	next();
};

const documentPolicyReportOnlyMiddleware: Connect.NextHandleFunction = (
	req,
	res,
	next,
) => {
	if (req.url === "/document-policy-ro.html") {
		res.setHeader("Cross-Origin-Embedder-Policy", "require-corp");
		res.setHeader("Document-Policy", "js-profiling");
		res.setHeader(
			"Document-Policy-Report-Only",
			"js-profiling=?0;report-to=default",
		);
		res.setHeader("Reporting-Endpoints", 'default="/reports"');
		res.setHeader("Content-Type", "text/html; charset=utf-8");
		res.end(`<!DOCTYPE html>
<title>document-policy-ro</title>
<p>Document Policy report-only</p>
<script>
if ("Profiler" in globalThis) {
	try {
		const profiler = new globalThis.Profiler({ sampleInterval: 10, maxBufferSize: 100 });
		profiler.stop().catch(() => {});
	} catch (err) {
		console.log("profiler ro error:", err);
	}
}
</script>`);
		return;
	}
	next();
};

export default defineConfig({
	plugins: [
		{
			name: "no-coep-page",
			configureServer(server) {
				server.middlewares.use(noCoepMiddleware);
				server.middlewares.use(documentPolicyReportOnlyMiddleware);
			},
			configurePreviewServer(server) {
				server.middlewares.use(noCoepMiddleware);
				server.middlewares.use(documentPolicyReportOnlyMiddleware);
			},
		},
	],
	build: {
		sourcemap: true,
		modulePreload: false,
		minify: false,
		cssMinify: false,
	},
	preview: {
		allowedHosts: true,
	},
	server: {
		headers: {
			"Connection-Allowlist-Report-Only":
				"(response-origin); report-to=default",
			"Content-Security-Policy":
				"img-src 'self' https://www.gstatic.com https://ichef.bbci.co.uk/; report-to default",
			"Content-Security-Policy-Report-Only":
				"script-src 'self' 'report-sha256'; connect-src 'self'; report-to default",
			"Cross-Origin-Embedder-Policy": 'require-corp; report-to="default"',
			"Cross-Origin-Embedder-Policy-Report-Only":
				'require-corp; report-to="default"',
			"Cross-Origin-Opener-Policy-Report-Only":
				'same-origin; report-to="default"',
			"Document-Isolation-Policy-Report-Only":
				'isolate-and-require-corp; report-to="default"',
			"Document-Policy": "js-profiling=?0;report-to=default",
			"Integrity-Policy-Report-Only":
				"blocked-destinations=(script style), endpoints=(default)",
			NEL: JSON.stringify({
				report_to: "nel",
				max_age: 600,
				success_fraction: 1,
				failure_fraction: 1,
			}),
			"Performance-Observer":
				'report-to="default", entry-types=("navigation" "mark" "visibility-state"), include-user-timing=("site-with-violations-mark"), capture-early-failures=?1',
			"Permissions-Policy": "unload=(), geolocation=(); report-to=default",
			"Reporting-Endpoints": 'default="/reports"',
			"Report-To": JSON.stringify({
				group: "nel",
				max_age: 600,
				endpoints: [{ url: "/reports" }],
			}),
		},
		proxy: {
			"/reports": "http://localhost:4174",
		},
	},
});
