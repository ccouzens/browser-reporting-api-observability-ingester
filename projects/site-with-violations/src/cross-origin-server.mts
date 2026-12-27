import * as http from "node:http";
import * as path from "node:path";
import { fileURLToPath } from "node:url";
import { serveStaticFile } from "./static.mts";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const CROSS_ORIGIN_DIR = path.resolve(
	__dirname,
	"..",
	"public",
	"cross-origin",
);

export function createCrossOriginServer(): http.Server {
	return http.createServer(async (req, res) => {
		const { pathname } = new URL(req.url ?? "/", "http://localhost");
		// Intentionally omit Cross-Origin-Resource-Policy and
		// Access-Control-Allow-Origin so COEP, DIP, Connection-Allowlist, and
		// no-CORS csp-hash tests trigger cleanly.
		await serveStaticFile(res, CROSS_ORIGIN_DIR, pathname);
	});
}
