addEventListener("unload", (event) => {
	console.log("unload", event);
});

navigator.geolocation?.getCurrentPosition(
	() => {},
	(err) => {
		console.log("geolocation error:", err);
	},
);
