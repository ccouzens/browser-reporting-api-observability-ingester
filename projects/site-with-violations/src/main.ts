import "./style.css";

const dataImage = new Image(1, 1);
dataImage.src =
	"data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAACXBIWXMAAAsTAAALEwEAmpwYAAAAD0lEQVR42gEEAPv/AAAAvADAAL0PT/jcAAAAAElFTkSuQmCC";
dataImage.alt = "blue pixel";
document.body.appendChild(dataImage);

const blobImage = new Image(1, 1);
blobImage.src = URL.createObjectURL(new Blob([]));
blobImage.alt = "broken pixel";

document.body.appendChild(blobImage);

// Generate a permissions policy / deprecation report
addEventListener("unload", (event) => {
	console.log("unload", event);
});

let popup: Window | null = null;

addEventListener("click", (event) => {
	const target = event.target;
	if (target instanceof HTMLButtonElement) {
		switch (target.id) {
			case "unresponsive":
				while (true) {}
			case "oom": {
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
				break;
			}
			case "windowopen": {
				popup = window.open("https://www.bbc.co.uk/");
				console.log(popup?.document.childNodes);
				break;
			}
			case "windowaccess": {
				// Access the popup after it finishes navigating to trigger a COOP access report.
				try {
					console.log("popup closed:", popup?.closed);
					console.log("popup location:", popup?.location.href);
				} catch (err) {
					console.log("popup access error:", err);
				}
				break;
			}
		}
	}
});

// Trigger report-only CSP eval and connect-src violations on load.
try {
	// biome-ignore lint/security/noGlobalEval: intentionally triggers a CSP-RO eval violation
	console.log("eval result:", globalThis.eval("1 + 1"));
} catch (err) {
	console.log("eval error:", err);
}

fetch("https://example.com/").catch((err) => {
	console.log("connect-src fetch error:", err);
});

// Trigger a performance.mark entry for Declarative Performance Observer.
performance.mark("site-with-violations-mark");

// Trigger a document-policy-violation report (enforced js-profiling=?0).
if ("Profiler" in globalThis) {
	try {
		const ProfilerCtor = (
			globalThis as typeof globalThis & {
				Profiler: new (options: {
					sampleInterval: number;
					maxBufferSize: number;
				}) => { stop: () => Promise<unknown> };
			}
		).Profiler;
		const profiler = new ProfilerCtor({
			sampleInterval: 10,
			maxBufferSize: 100,
		});
		profiler.stop().catch(() => {});
	} catch (err) {
		console.log("profiler error:", err);
	}
}

// Trigger a deprecation report (not blocked by Permissions-Policy: unload=()).
try {
	const xhr = new XMLHttpRequest();
	xhr.open("GET", "/", false);
	xhr.send();
} catch (err) {
	console.log("sync xhr error:", err);
}

navigator.vibrate(100);
