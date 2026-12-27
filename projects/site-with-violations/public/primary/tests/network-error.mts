fetch("/assets/ok.txt").catch((err: unknown) => {
	console.log("nel ok fetch error:", err);
});

fetch("/assets/missing").catch((err: unknown) => {
	console.log("nel missing fetch error:", err);
});
