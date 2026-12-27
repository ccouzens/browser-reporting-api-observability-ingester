try {
	const worker = new Worker("/tests/coep-worker.mts", { type: "module" });
	worker.addEventListener("error", (event) => {
		console.log("coep worker error:", event);
	});
} catch (err) {
	console.log("coep worker construction error:", err);
}
