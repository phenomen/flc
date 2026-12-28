// WebView2 has no setting for the spell checker. Fields inherit this from the root element.
(() => {
	const disable = () => {
		document.documentElement.spellcheck = false;
	};

	if (document.documentElement) disable();
	else document.addEventListener("DOMContentLoaded", disable, { once: true });
})();
