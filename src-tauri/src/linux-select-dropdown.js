// Workaround for native <select> popups closing as soon as they open with CEF on X11:
// https://github.com/chromiumembedded/cef/issues/3979
// Chromium's in-page picker needs no popup window. List boxes (`multiple`) never open a popup, so
// they keep their native look. CEF 158 is still affected and 160 only partly fixed: before removing
// this, check that long lists stay open too.
(() => {
	const inject = () => {
		const style = document.createElement("style");
		style.textContent =
			"select:not([multiple]), ::picker(select) { appearance: base-select !important; }";
		(document.head ?? document.documentElement).append(style);
	};

	if (document.documentElement) inject();
	else document.addEventListener("DOMContentLoaded", inject, { once: true });
})();
