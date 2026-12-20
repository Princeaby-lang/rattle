// Optional first-frame handler for mount(host, app, {hydrate}).
function warn(path, why) {
    console.warn("ui-web: " + why, path);
}

export function hydrate(host, app, {frame, build, syncAttrs, release, report = warn}) {
    // Look one sibling ahead so a missing or extra child need not displace
    // the following nodes. An id can distinguish siblings with the same tag.
    function matches(node, tree) {
        if (!node || tree === undefined) return false;
        if (typeof tree === "string") return node.nodeType === Node.TEXT_NODE && node.data === tree;
        const [tag, attrs] = tree;
        if (node.localName !== tag || node.getAttribute("id") !== (attrs.id ?? null)) return false;
        if (tag !== "input" && tag !== "textarea") return true;
        // Reusing a different control can redirect a draft to the wrong
        // handler. Match it before changing any attributes or reading edits.
        if (node.getAttribute("name") !== (attrs.name ?? null) ||
            node.getAttribute("form") !== (attrs.form ?? null)) return false;
        return tag !== "input" ||
            (node.getAttribute("type") || "text").toLowerCase() === (attrs.type || "text").toLowerCase();
    }

    function reconcile(parent, children, path = null) {
        for (let i = 0; i < children.length; i++) {
            const here = path === null ? [] : path.concat(i);
            const tree = children[i];
            const text = typeof tree === "string";
            const node = parent.childNodes[i];

            // The HTML parser drops empty text and joins adjacent text nodes.
            // Restore the indices the runtime will use without changing the text.
            if (tree === "" && !matches(node, tree)) {
                parent.insertBefore(parent.ownerDocument.createTextNode(""), node ?? null);
                continue;
            }
            if (text && node?.nodeType === Node.TEXT_NODE && node.data.startsWith(tree) &&
                node.data !== tree && typeof children[i + 1] === "string") {
                node.splitText(tree.length);
            }

            if (!matches(node, tree)) {
                if (matches(node?.nextSibling, tree)) {
                    report(here, "extra child");
                    node.remove();
                    i--;
                    continue;
                }
                if (!node || matches(node, children[i + 1])) {
                    report(here, "missing child");
                    parent.insertBefore(build(parent.ownerDocument, tree), node ?? null);
                    continue;
                }
                if (!text || node.nodeType !== Node.TEXT_NODE) {
                    report(here, "different node");
                    node.replaceWith(build(parent.ownerDocument, tree));
                    continue;
                }
            }

            if (text) {
                if (node.data !== tree) {
                    report(here, "different text");
                    node.data = tree;
                }
            } else {
                if (syncAttrs(node, tree[1])) report(here, "different attributes");
                reconcile(node, tree[2], here);
            }
        }
        while (parent.childNodes.length > children.length) {
            report(path === null ? [] : path.concat(children.length), "extra child");
            parent.childNodes[children.length].remove();
        }
    }

    const data = host.getAttribute("data-ui-state");
    if (data === null) throw new Error("ui-web: missing server state");
    const seed = new TextEncoder().encode(data);
    const address = app.ui_seed(seed.length);
    new Uint8Array(app.memory.buffer, address, seed.length).set(seed);
    const length = app.ui_hydrate();
    if (!length) throw new Error("ui-web: invalid server state");
    const tree = frame(length);
    release(host);
    reconcile(host, [tree]);

    // A user may already have typed while Wasm was loading. Pass the
    // current value to this app only, without firing a synthetic DOM event.
    return editedFields(host);
}

function editedFields(host) {
    // Ancestors may own the input handler. Compare with the value the
    // browser exposes, including its normalization of line endings.
    return Array.from(host.querySelectorAll("input, textarea")).filter(field => {
        if (field.localName === "textarea") {
            return field.value !== field.defaultValue.replace(/\r\n?/g, "\n");
        }
        return ["text", "search", "tel"].includes(field.type) &&
            field.value !== field.defaultValue.replace(/[\r\n]/g, "");
    });
}
