// Linux with CEF on X11: native <select> dropdowns are rendered as Views popup windows that
// get dismissed as soon as they map (CEF issue #3979, fixed upstream only after CEF 156).
// Opting every select into Chromium's in-page picker keeps the dropdown inside the page and
// avoids the native popup window entirely.
(() => {
	const id = "flc-linux-select-dropdown-fix";
	if (document.getElementById(id)) return;

	const inject = () => {
		if (document.getElementById(id)) return;

		const style = document.createElement("style");
		style.id = id;
		style.textContent = "select, ::picker(select) { appearance: base-select !important; }";

		const parent = document.head || document.documentElement;
		if (parent) parent.append(style);
	};

	if (document.head) inject();
	else if (document.documentElement) inject();
	else document.addEventListener("DOMContentLoaded", inject, { once: true });
})();
