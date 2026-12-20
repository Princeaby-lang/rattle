function check(ok, message) {
    if (!ok) throw new Error(message);
}

function counter_updates_in_browser(host, wasm) {
    const app = new WebAssembly.Instance(wasm).exports;
    const stop = mount(host, app);
    const button = host.querySelector("button");
    const span = button.querySelector("span");
    const text = span.firstChild;
    check(button.textContent === "Count 0", "initial counter");
    text.dispatchEvent(new Event("click", {bubbles: true}));
    check(button.textContent === "Count 0", "text targets do not trigger ancestor handlers");
    const observer = new MutationObserver(() => {});
    observer.observe(host, {childList: true, characterData: true, subtree: true});
    span.click(); // The handler belongs to the button, not the span.
    const writes = observer.takeRecords();
    observer.disconnect();
    check(host.textContent === "Count 1", "counter click");
    check(writes.length === 1 && writes[0].target === text, "one existing text node changed");

    // A new descendant with its own handler must win. Only one app receives it.
    const other = new WebAssembly.Instance(wasm).exports;
    const detach = mount(span, other);
    span.querySelector("button").click();
    check(span.textContent === "Count 1", "nested event");
    detach();
    check(span.firstChild === text, "nested unmount restored parent content");

    const second = mount(span, other);
    button.click(); // The parent now needs to update the nested host's contents.
    check(!other.ui_bytes(1) && span.firstChild === text && text.data === "2", "parent resumed");
    second();

    mount(span, other);
    const orphan = span.firstChild;
    stop();
    orphan.click();
    check(!other.ui_bytes(1) && !span.querySelector("button"), "nested app released with parent");
    check(!host.firstChild && !app.ui_bytes(1), "unmount released the page");
    const again = mount(host, app);
    stop(); // A stale disposer cannot tear down the new app.
    host.firstChild.click();
    check(host.textContent === "Count 1", "one listener after remount");
    again();

    // Discarding a branch must also retire any apps mounted below it.
    for (const patch of [["remove", [], 0], ["replace", [0], "new"]]) {
        host.replaceChildren(build(host.ownerDocument, ["div", {}, [["section", {}, [["p", {}, []]]]]]));
        const nested = host.querySelector("p");
        mount(nested, other);
        apply(host, patch);
        check(!other.ui_bytes(1) && !nested.firstChild, "discarded branch released its app");
    }
    host.replaceChildren();
}

function patch_kinds_preserve_nodes(host) {
    host.replaceChildren(document.createTextNode(""));
    apply(host, ["replace", [], ["section", {}, ["a", ["input", {id: "old"}, []]]]]);
    const list = host.firstChild;
    const field = list.lastChild;
    field.value = "edited";
    field.focus();
    apply(host, ["move", [], 1, 0]);
    check(list.firstChild === field && document.activeElement === field, "identity and focus");
    apply(host, ["attrs", [0], {title: "日本語"}]);
    check(!field.hasAttribute("id") && field.title === "日本語", "attribute update");
    apply(host, ["insert", [], 1, ["b", {}, ["<i>⚙</i>"]]]);
    check(list.querySelector("b").firstChild.data === "<i>⚙</i>", "literal text");
    apply(host, ["move", [], 0, 2]);
    apply(host, ["remove", [], 1]);
    check(list.lastChild === field && field.value === "edited", "forward move and removal");
    check(list.textContent === "<i>⚙</i>" && list.childNodes.length === 2, "final tree");

    // Exercise the insertBefore fallback even on browsers with moveBefore.
    const shadow = host.appendChild(document.createElement("div")).attachShadow({mode: "open"});
    shadow.appendChild(list);
    list.moveBefore = undefined;
    field.focus();
    field.setSelectionRange(1, 4, "backward");
    apply(shadow, ["move", [], 1, 0]);
    check(shadow.activeElement === field && list.firstChild === field && field.value === "edited" &&
          field.selectionStart === 1 && field.selectionEnd === 4 && field.selectionDirection === "backward",
          "fallback preserves focus and selection in a shadow root");
    host.replaceChildren();

    // A changed value can clear a draft after submit. A matching echo
    // or an unrelated patch must leave the user's edit alone.
    host.appendChild(build(document, ["input", {value: "old"}, []]));
    const input = host.firstChild;
    input.focus();
    input.value = "draft";
    input.setSelectionRange(1, 3);
    apply(host, ["attrs", [], {value: "old", title: "editing"}]);
    check(input.value === "draft", "unchanged default preserves edits");
    apply(host, ["attrs", [], {value: "draft"}]);
    check(input.selectionStart === 1 && input.selectionEnd === 3, "echo preserves selection");
    apply(host, ["attrs", [], {value: ""}]);
    check(input.value === "" && input.defaultValue === "", "clear a dirty input");
    apply(host, ["attrs", [], {value: "ignored", type: "file"}]);
    check(input.type === "file" && input.value === "", "never assign a file path");
    host.replaceChildren();
}

// A custom element can send input from inside setAttribute. Ignore it
// while the DOM still has a mix of old and new node positions.
function rendering_cannot_trigger_another_dispatch(host) {
    customElements.define("step-box", class extends HTMLElement {
        static observedAttributes = ["data-step"];
        attributeChangedCallback(name, before, value) {
            if (value === "1") this.dispatchEvent(new Event("input", {bubbles: true}));
        }
    });
    const memory = new WebAssembly.Memory({initial: 1});
    const bytes = new Uint8Array(memory.buffer);
    const put = value => new TextEncoder().encodeInto(JSON.stringify(value), bytes).written;
    const attrs = step => ({"data-on-click": "add", "data-on-input": "add", "data-step": String(step)});
    let step = 0;
    let depth;
    const stop = mount(host, {
        memory,
        ui_bytes: () => 0,
        ui_start: () => put(["step-box", attrs(0), ["0"]]),
        ui_event() {
            depth = new DataView(memory.buffer).getUint32(4, true);
            step++;
            return put([false, false, [["attrs", [], attrs(step)], ["text", [0], String(step)]]]);
        },
        ui_stop() {},
    });
    host.firstChild.click();
    check(host.firstChild.dataset.step === "1" && host.textContent === "1", "atomic frame");
    host.firstChild.dispatchEvent(new Event("input", {bubbles: true}));
    check(host.firstChild.dataset.step === "2" && host.textContent === "2", "input after frame");
    const shadow = host.firstChild.attachShadow({mode: "open"});
    shadow.appendChild(document.createElement("button")).click();
    check(step === 3 && depth === 0, "the custom element is the target in the app tree");
    stop();
}

function hydrate_and_click(host, wasm) {
    const instance = () => new WebAssembly.Instance(wasm).exports;
    const original = host.cloneNode(true);
    const title = host.querySelector("h1");
    const field = host.querySelector("input");
    const button = host.querySelector("button");
    const count = button.firstChild;
    field.value = "in progress";
    field.focus();
    field.setSelectionRange(2, 5);
    const writes = new MutationObserver(() => {});
    writes.observe(host, {subtree: true, childList: true, attributes: true, characterData: true});
    const stop = mount(host, instance(), {hydrate, report: (_, why) => { throw new Error(why); }});
    check(!writes.takeRecords().length, "no DOM writes during hydration");
    check(title.textContent === 'Ü & "🐍" <b>名</b>' && !title.querySelector("b"), "server data");
    check(document.activeElement === field && field.value === "in progress" &&
          field.selectionStart === 2 && field.selectionEnd === 5, "early edit and selection");
    button.click();
    const updates = writes.takeRecords();
    writes.disconnect();
    check(updates.length === 1 && updates[0].target === count && count.data === "42",
          "one update from the restored count");
    field.dispatchEvent(new KeyboardEvent("keydown", {bubbles: true, key: "Enter"}));
    check(title.textContent === "in progress", "app received the edit made before hydration");
    stop();

    function repair(corrupt, expected) {
        const copy = original.cloneNode(true);
        const live = copy.querySelector("button");
        corrupt(copy.firstChild);
        const issues = [];
        const detach = mount(copy, instance(), {hydrate, report: (path, why) =>
            issues.push(path.join(".") + " " + why)});
        check(issues.length === 1 && issues[0] === expected, "reported " + issues);
        check(copy.isEqualNode(original) && copy.querySelector("button") === live, "local repair");
        live.click();
        check(live.textContent === "42", "repaired button");
        detach();
    }
    repair(root => root.querySelector("input").remove(), "1 missing child");
    repair(root => root.firstChild.after(document.createElement("i")), "1 extra child");
    repair(root => root.lastChild.setAttribute("data-on-click", "wrong"), "2 different attributes");
    repair(root => root.firstChild.firstChild.data = "wrong", "0.0 different text");
    repair(root => root.firstChild.replaceWith(document.createElement("h2")), "0 different node");

    // A different form control can hold a draft for a completely
    // different field. It must not be reused or replayed to this app.
    for (const attr of ["id", "name", "form", "type"]) {
        const copy = original.cloneNode(true);
        const old = copy.querySelector("input");
        const neighbor = copy.querySelector("button");
        old.setAttribute(attr, attr === "type" ? "password" : "old");
        old.value = "unrelated";
        const issues = [];
        const detach = mount(copy, instance(), {hydrate, report: path => issues.push(path)});
        const fresh = copy.querySelector("input");
        check(fresh !== old && fresh.value === "" && copy.querySelector("button") === neighbor,
              "repair only the mismatched field: " + attr);
        check(issues.length === 1 && issues[0].join(".") === "1", "field mismatch reported");
        fresh.dispatchEvent(new KeyboardEvent("keydown", {bubbles: true, key: "Enter"}));
        check(copy.querySelector("h1").textContent === "", "no draft from another field");
        detach();
    }

    const broken = original.cloneNode(true);
    broken.setAttribute("data-ui-state", "null");
    const old = broken.firstChild;
    let rejected = false;
    try { mount(broken, instance(), {hydrate}); } catch (e) {
        rejected = e.message.includes("invalid server state");
    }
    check(rejected && broken.firstChild === old, "invalid snapshot leaves the server view visible");
}

function hydrate_joined_text(host, wasm) {
    const button = host.querySelector("button");
    const title = host.querySelector("h1");
    const first = button.firstChild;
    check(!title.firstChild && first.data === "🐍 41", "parser joined adjacent text");
    const app = new WebAssembly.Instance(wasm).exports;
    const stop = mount(host, app, {hydrate, report: (_, why) => { throw new Error(why); }});
    check(title.firstChild.data === "" && first.data === "🐍 ", "text boundaries restored");
    const last = button.lastChild;
    button.click();
    check(button.firstChild === first && last.data === "42" && button.textContent === "🐍 42",
          "patch reached the second text node");
    stop();
}

function initial_edits_follow_input_rules() {
    const root = document.createElement("form");
    root.setAttribute("data-on-input", "edit");
    const text = root.appendChild(document.createElement("input"));
    const multi = root.appendChild(document.createElement("textarea"));
    const secret = root.appendChild(document.createElement("input"));
    secret.type = "password";
    secret.value = "private";
    text.defaultValue = "blue\nberry";
    multi.defaultValue = "blue\r\nberry";
    check(!editedFields(root).length, "normalized defaults are not edits");
    text.setAttribute("data-on-input", "edit");
    multi.setAttribute("data-on-input", "edit");
    check(!editedFields(root).length, "bound defaults are unchanged");
    text.removeAttribute("data-on-input");
    multi.removeAttribute("data-on-input");
    text.value = "";
    multi.value = "tea";
    const edits = editedFields(root);
    check(edits.length === 2 && edits[0] === text && edits[1] === multi, "delegate early edits");

    // A suggestion must not overwrite an edit, but a different control
    // must not receive the old draft even if its DOM node survives.
    const changes = [{value: "suggestion"}, {id: "new"}, {name: "new"}, {form: "new"},
                     {type: "password"}, {"data-on-input": "other"}];
    const fields = changes.map(() => root.appendChild(document.createElement("input")));
    for (const field of fields) field.value = "my draft";
    const host = document.createElement("div");
    host.appendChild(root);
    const memory = new WebAssembly.Memory({initial: 1});
    const bytes = new Uint8Array(memory.buffer);
    const values = [];
    let length;
    const stop = mount(host, {
        memory,
        ui_bytes(n) { length = n; return 0; },
        ui_event() {
            // Skip kind, depth and the single child index.
            values.push(new TextDecoder().decode(bytes.subarray(12, length)));
            const patches = values.length === 1
                ? changes.map((attrs, i) => ["attrs", [3 + i], attrs]) : [];
            return new TextEncoder().encodeInto(JSON.stringify([false, false, patches]), bytes).written;
        },
        ui_stop() {},
    }, {hydrate: editedFields});
    check(values.join("|") === "|tea|my draft" && fields[0].value === "my draft", "pending draft");
    check(fields.slice(1).every(field => field.value === ""), "no draft after rebinding");
    stop();
}
