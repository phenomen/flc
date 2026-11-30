import {
	createChange,
	createReorder,
	definePrimitive,
	type ChangeDetails,
	type ReorderDraft,
	type ReorderReason
} from "@ui-sdk/core";
import { createParts } from "@ui-sdk/svelte/primitive";

import { animateReorder } from "./reorder-motion.js";

type SortableListOptions = {
	value?: string[];
	onValueChange?: (value: string[], details: ChangeDetails<ReorderReason>) => void;
	label?: (key: string) => string | undefined;
};

const sortableList = definePrimitive({
	name: "sortable",
	options: { value: "list", onValueChange: "callback", label: "value" },
	controlled: ["value"],
	state: (options: SortableListOptions) => ({
		value: options.value ?? [],
		moving: null as ReorderDraft | null
	}),
	sync: (options) => (options.value === undefined ? {} : { value: options.value }),
	api: (context) => {
		const change = createChange(context);
		const reorder = createReorder(context, {
			slot: "item",
			key: "value",
			draft: "moving",
			set: (value, details) => change("value", value, details),
			label: (key) => context.options().label?.(key)
		});

		return { reorder };
	},
	slots: (slot) => ({
		root: slot({}),
		list: slot<object, { order: string[] }>({
			role: "list",
			state: (state, { api }) => ({ order: api.reorder.order(state) }),
			bind: (el) => animateReorder(el)
		}),
		item: slot<{ value: string }, { moving: boolean; dragging: boolean }>({
			props: { value: "string" },
			role: "listitem",
			state: (state, { api, key }) => ({
				moving: api.reorder.moving(state, key),
				dragging: api.reorder.dragging(state, key)
			}),
			attrs: (state, { api, key }) => ({
				"data-moving": api.reorder.moving(state, key) ? "" : undefined,
				"data-dragging": api.reorder.dragging(state, key) ? "" : undefined
			}),
			bind: (el, part) => part.api.reorder.bind(el, part)
		}),
		handle: slot<{ value: string }>({
			props: { value: { kind: "string", from: "item", required: true } },
			role: "button",
			focus: "native",
			press: { none: "Space and Enter pick the item up in keydown, so a press does nothing." },
			attrs: (state, { id, api, key }) => ({
				"type": "button",
				"aria-roledescription": "drag handle",
				"aria-describedby": `${id}-instructions`,
				"data-moving": api.reorder.moving(state, key) ? "" : undefined
			}),
			on: {
				keydown: (event, { api, key }) => {
					api.reorder.keydown(event as KeyboardEvent, key);
				},
				pointerdown: (event, { api, key }) => api.reorder.pointerdown(event as PointerEvent, key)
			}
		}),
		instructions: slot({
			attrs: (_state, { id }) => ({ id: `${id}-instructions`, hidden: "" })
		})
	})
});

const {
	Root: Sortable,
	List: SortableList,
	Item: SortableItem,
	Handle: SortableHandle,
	Instructions: SortableInstructions
} = createParts(sortableList, {
	root: "div",
	list: "ul",
	item: "li",
	handle: "button",
	instructions: "p"
});

export { Sortable, SortableHandle, SortableInstructions, SortableItem, SortableList };
