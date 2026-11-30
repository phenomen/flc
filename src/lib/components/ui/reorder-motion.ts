const EASE = "cubic-bezier(0.22, 1, 0.36, 1)";

function animateReorder(list: HTMLElement, { duration = 220 } = {}) {
	const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
	const tops = new WeakMap<Element, number>();
	const drags = new WeakMap<Element, { x: number; y: number }>();
	const items = () => [...list.children] as HTMLElement[];

	const measure = () => {
		for (const el of items()) tops.set(el, el.offsetTop);
	};

	// offsetTop ignores transforms, so a move during a running animation still
	// starts from the right place; composite "add" stacks it on the one in flight.
	const play = () => {
		for (const el of items()) {
			const top = el.offsetTop;
			const previous = tops.get(el);
			tops.set(el, top);

			if (reducedMotion.matches || el.hasAttribute("data-dragging")) continue;

			if (previous === undefined) {
				el.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 160, easing: "ease-out" });
			} else if (previous !== top) {
				el.animate([{ transform: `translateY(${previous - top}px)` }, { transform: "none" }], {
					duration,
					easing: EASE,
					composite: "add"
				});
			}
		}
	};

	const settle = (el: HTMLElement) => {
		const offset = drags.get(el);
		drags.delete(el);
		if (!offset || reducedMotion.matches) return;

		el.animate([{ transform: `translate(${offset.x}px, ${offset.y}px)` }, { transform: "none" }], {
			duration: 180,
			easing: EASE
		});
	};

	const mutations = new MutationObserver((records) => {
		let layoutChanged = false;

		for (const record of records) {
			const el = record.target as HTMLElement;

			if (record.type === "childList") {
				layoutChanged = true;
			} else if (record.attributeName === "style" && el.hasAttribute("data-dragging")) {
				const x = parseFloat(el.style.getPropertyValue("--drag-x"));
				const y = parseFloat(el.style.getPropertyValue("--drag-y"));
				if (!Number.isNaN(x) || !Number.isNaN(y)) drags.set(el, { x: x || 0, y: y || 0 });
			} else if (record.attributeName === "data-dragging" && !el.hasAttribute("data-dragging")) {
				settle(el);
			}
		}

		if (layoutChanged) play();
	});

	const resizes = new ResizeObserver(measure);

	measure();
	mutations.observe(list, {
		childList: true,
		subtree: true,
		attributes: true,
		attributeFilter: ["style", "data-dragging"]
	});
	resizes.observe(list);

	return () => {
		mutations.disconnect();
		resizes.disconnect();
	};
}

export { animateReorder };
