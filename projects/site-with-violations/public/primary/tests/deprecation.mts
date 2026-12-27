addEventListener("unload", (event) => {
	console.log("unload", event);
});

try {
	const xhr = new XMLHttpRequest();
	xhr.open("GET", "/assets/ok.txt", false);
	xhr.send();
} catch (err) {
	console.log("sync xhr error:", err);
}
