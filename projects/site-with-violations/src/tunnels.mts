import { type ChildProcess, spawn } from "node:child_process";

const TRYCLOUDFLARE_URL_RE = /https:\/\/[a-z0-9-]+\.trycloudflare\.com/;
const DEFAULT_TIMEOUT_MS = 30_000;

export interface QuickTunnel {
	url: string;
	close: () => void;
}

export function startQuickTunnel(
	localUrl: string,
	timeoutMs = DEFAULT_TIMEOUT_MS,
): Promise<QuickTunnel> {
	return new Promise((resolve, reject) => {
		const child: ChildProcess = spawn(
			"cloudflared",
			["tunnel", "--url", localUrl],
			{ stdio: ["ignore", "pipe", "pipe"] },
		);

		let output = "";

		const cleanup = () => {
			clearTimeout(timer);
			child.stdout?.off("data", handleChunk);
			child.stderr?.off("data", handleChunk);
		};

		const timer = setTimeout(() => {
			cleanup();
			child.kill("SIGTERM");
			reject(
				new Error(
					`Timed out waiting for cloudflared tunnel for ${localUrl}.\n${output}`,
				),
			);
		}, timeoutMs);

		const handleChunk = (chunk: Buffer) => {
			const text = chunk.toString("utf8");
			output += text;
			const match = TRYCLOUDFLARE_URL_RE.exec(text);
			if (match) {
				cleanup();
				resolve({
					url: match[0],
					close: () => {
						if (!child.killed) {
							child.kill("SIGTERM");
						}
					},
				});
			}
		};

		child.stdout?.on("data", handleChunk);
		child.stderr?.on("data", handleChunk);

		child.on("error", (err) => {
			cleanup();
			reject(
				new Error(
					`Failed to spawn cloudflared for ${localUrl}: ${err.message}`,
				),
			);
		});

		child.on("exit", (code, signal) => {
			cleanup();
			reject(
				new Error(
					`cloudflared exited early for ${localUrl} (code=${code}, signal=${signal}).\n${output}`,
				),
			);
		});
	});
}
