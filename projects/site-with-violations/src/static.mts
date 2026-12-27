import { readFile } from "node:fs/promises";
import type * as http from "node:http";
import { stripTypeScriptTypes } from "node:module";
import * as path from "node:path";

export type HeadersMap = Record<string, string>;

const CONTENT_TYPES: Record<string, string> = {
	".css": "text/css; charset=utf-8",
	".html": "text/html; charset=utf-8",
	".js": "text/javascript; charset=utf-8",
	".mjs": "text/javascript; charset=utf-8",
	".mts": "text/javascript; charset=utf-8",
	".png": "image/png",
	".svg": "image/svg+xml",
	".txt": "text/plain; charset=utf-8",
};

function resolvePublicPath(rootDir: string, pathname: string): string | null {
	const relative = pathname.replace(/^\/+/, "");
	const resolved = path.resolve(rootDir, relative);
	return resolved.startsWith(`${rootDir}${path.sep}`) ? resolved : null;
}

export async function serveStaticFile(
	res: http.ServerResponse,
	rootDir: string,
	pathname: string,
	options?: {
		transformText?: (text: string) => string;
		extraHeaders?: HeadersMap;
	},
): Promise<void> {
	const filePath = resolvePublicPath(rootDir, pathname);
	if (!filePath) {
		res.writeHead(403, { "Content-Type": "text/plain; charset=utf-8" });
		res.end("forbidden\n");
		return;
	}

	const ext = path.extname(filePath);
	const contentType = CONTENT_TYPES[ext];
	if (!contentType) {
		res.writeHead(404, { "Content-Type": "text/plain; charset=utf-8" });
		res.end("not found\n");
		return;
	}

	try {
		let body: Buffer | string = await readFile(filePath);
		if (ext === ".mts") {
			body = stripTypeScriptTypes(body.toString("utf8"), { mode: "strip" });
		}
		if (contentType.startsWith("text/") && options?.transformText) {
			body = options.transformText(body.toString("utf8"));
		}

		res.writeHead(200, {
			"Content-Type": contentType,
			"Cache-Control": "no-store",
			...options?.extraHeaders,
		});
		res.end(body);
	} catch (err) {
		if (err instanceof Error && "code" in err && err.code === "ENOENT") {
			res.writeHead(404, { "Content-Type": "text/plain; charset=utf-8" });
			res.end("not found\n");
		} else {
			console.error(`Failed to serve ${pathname}:`, err);
			res.writeHead(500, { "Content-Type": "text/plain; charset=utf-8" });
			res.end("internal server error\n");
		}
	}
}
