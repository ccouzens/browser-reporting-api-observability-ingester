import type * as http from "node:http";
import { createCrossOriginServer } from "./cross-origin-server.mts";
import { createPrimaryServer } from "./primary-server.mts";
import { type QuickTunnel, startQuickTunnel } from "./tunnels.mts";

const PORT = 4173;
const CROSS_ORIGIN_PORT = 4175;
const USE_TUNNEL = process.argv.includes("--tunnel");

function listen(server: http.Server, port: number): Promise<void> {
	return new Promise((resolve, reject) => {
		server.once("error", reject);
		server.listen(port, () => {
			server.off("error", reject);
			resolve();
		});
	});
}

async function main(): Promise<void> {
	let crossOriginUrl = `http://localhost:${CROSS_ORIGIN_PORT}`;
	const tunnels: QuickTunnel[] = [];

	const primaryServer = createPrimaryServer(() => crossOriginUrl);
	const crossOriginServer = createCrossOriginServer();

	const shutdown = (exitCode = 0) => {
		for (const tunnel of tunnels) {
			tunnel.close();
		}
		primaryServer.close();
		crossOriginServer.close();
		process.exit(exitCode);
	};

	process.on("SIGINT", () => shutdown(0));
	process.on("SIGTERM", () => shutdown(0));

	await Promise.all([
		listen(primaryServer, PORT),
		listen(crossOriginServer, CROSS_ORIGIN_PORT),
	]);

	console.log(`primary server listening on http://localhost:${PORT}/`);
	console.log(
		`cross-origin server listening on http://localhost:${CROSS_ORIGIN_PORT}/`,
	);

	if (USE_TUNNEL) {
		try {
			const [primaryTunnel, crossOriginTunnel] = await Promise.all([
				startQuickTunnel(`http://localhost:${PORT}`),
				startQuickTunnel(`http://localhost:${CROSS_ORIGIN_PORT}`),
			]);
			tunnels.push(primaryTunnel, crossOriginTunnel);
			crossOriginUrl = crossOriginTunnel.url;
			console.log(`primary tunnel: ${primaryTunnel.url}`);
			console.log(`cross-origin tunnel: ${crossOriginTunnel.url}`);
		} catch (err) {
			console.error("Failed to start cloudflared tunnels:", err);
			shutdown(1);
		}
	} else {
		console.log(`using cross-origin URL: ${crossOriginUrl}`);
	}
}

await main();
