let popup: Window | null = null;

document.getElementById("windowopen")?.addEventListener("click", () => {
	popup = window.open("{{CROSS_ORIGIN_URL}}/popup.html");
	console.log("opened popup:", popup);
});

document.getElementById("windowaccess")?.addEventListener("click", () => {
	try {
		console.log("popup closed:", popup?.closed);
		console.log("popup location:", popup?.location.href);
	} catch (err) {
		console.log("popup access error:", err);
	}
});
