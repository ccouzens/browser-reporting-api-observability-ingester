interface ProfilerInstance {
	stop: () => Promise<unknown>;
}

interface ProfilerConstructor {
	new (options: {
		sampleInterval: number;
		maxBufferSize: number;
	}): ProfilerInstance;
}

if ("Profiler" in globalThis) {
	try {
		const ProfilerCtor = (
			globalThis as typeof globalThis & { Profiler: ProfilerConstructor }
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
