document.getElementById("unresponsive")?.addEventListener("click", () => {
	while (true) {}
});

document.getElementById("oom")?.addEventListener("click", () => {
	// Allocate retained buffers while yielding so the main thread stays responsive.
	const chunks: Uint8Array[] = [];
	let chunkBytes = 64 * 1024 * 1024;
	let totalBytes = 0;
	const allocate = () => {
		try {
			const buf = new Uint8Array(chunkBytes);
			buf.fill(1);
			chunks.push(buf);
			totalBytes += chunkBytes;
			console.log("allocated", totalBytes / (1024 * 1024), "MiB");
			setTimeout(allocate, 0);
		} catch (err) {
			console.log("oom allocation error:", err);
			if (chunkBytes > 1024 * 1024) {
				chunkBytes /= 2;
				setTimeout(allocate, 0);
			}
		}
	};
	allocate();
});
