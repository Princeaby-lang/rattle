// A frame contains one tree on startup and an ordered list of patches later.
// Every path is relative to the app root. Text nodes count as children.
function build(doc, tree) {
    if (typeof tree === "string") return doc.createTextNode(tree);
    const [tag, attrs, children] = tree;
    const node = doc.createElement(tag);
    for (const [name, value] of Object.entries(attrs)) node.setAttribute(name, value);
    for (const child of children) node.appendChild(build(doc, child));
    return node;
}

function syncAttrs(node, attrs) {
    let changed = false;
    for (const name of node.getAttributeNames()) {
        if (!Object.hasOwn(attrs, name)) {
            node.removeAttribute(name);
            changed = true;
        }
    }
    for (const [name, value] of Object.entries(attrs)) {
        if (node.getAttribute(name) !== value) {
            node.setAttribute(name, value);
            changed = true;
        }
    }
    return changed;
}

function move(parent, from, to) {
    const child = parent.childNodes[from];
    // The destination is measured after removing the source.
    const before = parent.childNodes[to + (from < to ? 1 : 0)] ?? null;
    if (parent.moveBefore) {
        parent.moveBefore(child, before);
    } else {
        // Older browsers blur the active element when reparenting it.
        // In a shadow tree the document only knows the outer host.
        const focused = parent.getRootNode().activeElement;
        const restore = child.contains(focused);
        parent.insertBefore(child, before);
        if (restore) focused.focus({preventScroll: true});
    }
}

// During replay a patch can reuse a node for a different field or
// change an ancestor's input handler. Drop the draft before rebinding.
function discardReboundEdits(node, attrs, pending) {
    const changed = name => node.getAttribute(name) !== (attrs[name] ?? null);
    const different = pending.has(node) && (["id", "name", "form"].some(changed) ||
        (node.localName === "input" && node.type !== (attrs.type || "text").toLowerCase()));
    if (!different && !changed("data-on-input")) return;
    for (const field of pending) {
        if (!node.contains(field)) continue;
        pending.delete(field);
        field.value = field === node && node.localName === "input" ? attrs.value ?? "" : field.defaultValue;
    }
}

function apply(host, [op, path, a, b], pending) {
    let node = host.firstChild;
    for (const index of path) {
        // The outer runtime owns the original children. Restore them if
        // this patch needs to descend into a nested app's host.
        active.get(node)?.();
        node = node.childNodes[index];
    }
    if (!node) throw new Error("missing node at " + JSON.stringify(path));
    if (op === "insert" || op === "remove" || op === "move") active.get(node)?.();
    switch (op) {
        case "replace":
            release(node);
            node.replaceWith(build(host.ownerDocument, a));
            break;
        case "text":
            if (node.nodeType !== Node.TEXT_NODE) throw new Error("expected a text node");
            node.data = a;
            break;
        case "attrs": {
            if (pending?.size) discardReboundEdits(node, a, pending);
            // After an edit, changing the value attribute only changes the
            // default. An explicit new value should also reach the live input.
            const updateValue = node.localName === "input" && Object.hasOwn(a, "value") &&
                node.getAttribute("value") !== a.value && !pending?.has(node);
            syncAttrs(node, a);
            // Check the final type. Avoid resetting the cursor on input echoes.
            if (updateValue && node.type !== "file" && node.value !== a.value) node.value = a.value;
            break;
        }
        case "insert":
            if (a > node.childNodes.length) throw new Error("bad insertion index");
            node.insertBefore(build(host.ownerDocument, b), node.childNodes[a] ?? null);
            break;
        case "remove":
            release(node.childNodes[a]);
            node.childNodes[a].remove();
            break;
        case "move":
            if (b >= node.childNodes.length) throw new Error("bad move index");
            move(node, a, b);
            break;
        default:
            throw new Error("unknown patch " + op);
    }
}

const active = new WeakMap();

// Removing a DOM node alone would leave nested Wasm instances running.
function release(node) {
    const stop = active.get(node);
    if (stop) stop();
    else for (const child of node.childNodes) release(child);
}

const events = ["click", "input", "submit", "keydown"];

// Use one WebAssembly instance per host. Call the returned function to unmount.
export function mount(host, app, {hydrate, report} = {}) {
    if (active.has(host) || active.has(app)) throw new Error("already mounted");
    const encoder = new TextEncoder();
    const decoder = new TextDecoder("utf-8", {fatal: true});

    function bytes(length) {
        // Get the pointer first: allocating may grow memory and detach its old buffer.
        const address = app.ui_bytes(length);
        return new Uint8Array(app.memory.buffer, address, length);
    }

    function frame(length) {
        if (!length) throw new Error("ui-web: dispatch failed");
        return JSON.parse(decoder.decode(bytes(length)));
    }

    // An attribute callback can fire before later moves in the same
    // frame. Only dispatch against the completed tree.
    let applying = false;
    function handle(event) {
        if (applying) return;
        deliver(event.type, event.target, event);
    }

    function deliver(type, target, event, pending) {
        const path = [];
        let handled = false;
        // event.target is retargeted at a shadow boundary. The component's
        // internal nodes have no indices in the app's tree.
        for (let node = target; node !== host; node = node.parentNode) {
            if (!node || active.has(node)) return; // Event inside another mounted app.
            if (node.nodeType !== Node.ELEMENT_NODE) return;
            handled ||= node.hasAttribute("data-on-" + type);
            const parent = node.parentNode;
            if (!parent) return;
            if (parent !== host) path.push(Array.prototype.indexOf.call(parent.childNodes, node));
        }
        if (!handled) return;
        try {
            // Little-endian words: kind, child count, child indices, then
            // a pair of signed coordinates or the remaining UTF-8 bytes.
            const kind = events.indexOf(type);
            const text = kind === 1 ? target.value : kind === 3 ? event.key : "";
            const payload = encoder.encode(text ?? "");
            const offset = 8 + 4 * path.length;
            const input = bytes(offset + (kind === 0 ? 8 : payload.length));
            const words = new DataView(input.buffer, input.byteOffset, input.byteLength);
            words.setUint32(0, kind, true);
            words.setUint32(4, path.length, true);
            path.reverse().forEach((child, i) => words.setUint32(8 + 4 * i, child, true));
            if (kind === 0) {
                words.setInt32(offset, event.clientX ?? 0, true);
                words.setInt32(offset + 4, event.clientY ?? 0, true);
            } else {
                input.set(payload, offset);
            }
            const [stop, prevent, patches] = frame(app.ui_event());
            if (stop) event?.stopPropagation();
            if (prevent) event?.preventDefault();
            if (patches === null) throw new Error("ui-web: runaway event");
            applying = true;
            try {
                for (const change of patches) {
                    if (!live) break;
                    apply(host, change, pending);
                }
            } finally {
                applying = false;
            }
        } catch (error) {
            // The runtime and the DOM may now disagree. Stop taking events.
            unmount();
            throw error;
        }
    }

    let live = false;
    const saved = host.ownerDocument.createDocumentFragment();
    function unmount() {
        if (!live) return;
        live = false;
        active.delete(host);
        active.delete(app);
        for (const type of events) host.removeEventListener(type, handle);
        release(host);
        app.ui_stop();
        host.replaceChildren(saved);
    }

    try {
        const root = hydrate ? null : build(host.ownerDocument, frame(app.ui_start()));
        if (!hydrate) release(host);
        for (let parent = host.parentNode; parent; parent = parent.parentNode) {
            if (active.has(parent)) {
                if (hydrate) throw new Error("ui-web: hydration needs an independent host");
                while (host.firstChild) saved.appendChild(host.firstChild);
                break;
            }
        }
        const edits = hydrate?.(host, app, {frame, build, syncAttrs, report, release});
        live = true;
        active.set(app, unmount);
        active.set(host, unmount);
        if (root) host.replaceChildren(root);
        for (const type of events) host.addEventListener(type, handle);
        // A handler can move or remove another edited field, or suggest a
        // default for it. Keep each draft until its own turn to dispatch.
        if (edits) {
            const pending = new Set(edits);
            for (const field of pending) {
                pending.delete(field);
                if (host.contains(field)) deliver("input", field, undefined, pending);
            }
        }
    } catch (error) {
        if (live) unmount();
        else app.ui_stop();
        throw error;
    }
    return unmount;
}
