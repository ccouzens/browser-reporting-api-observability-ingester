try {
	// biome-ignore lint/security/noGlobalEval: intentionally triggers a CSP-RO eval violation
	console.log("eval result:", globalThis.eval("1 + 1"));
} catch (err) {
	console.log("eval error:", err);
}

fetch("/assets/ok.txt").catch((err: unknown) => {
	console.log("connect-src fetch error:", err);
});
