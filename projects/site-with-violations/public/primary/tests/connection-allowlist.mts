fetch("{{CROSS_ORIGIN_URL}}/ok.txt").catch((err: unknown) => {
	console.log("connection-allowlist fetch error:", err);
});
