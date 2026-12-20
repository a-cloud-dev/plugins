import { test } from "node:test";
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { runInThisContext } from "node:vm";

const source = await readFile(new URL("../tools/bridge.js", import.meta.url), "utf-8");
const connectDrive = runInThisContext(`(function(){ ${source}; return connectDrive; })()`);
const archive = Uint8Array.of(0x50, 0x4b, 3, 4, 5).buffer;

function bridge(canEdit, filename = "Original.figcraft") {
    const canvas = new EventTarget();
    const host = new EventTarget();
    const messages = [];
    const saves = [];
    const opened = [];
    host.parent = { postMessage: message => messages.push(message) };
    const child = (type, detail) => canvas.dispatchEvent(new CustomEvent(type, { detail }));
    const parent = (data, origin = host.parent) => host.dispatchEvent(Object.assign(new Event("message"), { source: origin, data }));
    canvas.addEventListener("figcraft:saved", event => saves.push(event.detail.id));
    canvas.addEventListener("figcraft:open", event => opened.push(event.detail.name));
    connectDrive(canvas, host);
    child("figcraft:ready");
    parent({ type: "acloud:init", name: filename, bytes: archive, canEdit });
    return { messages, saves, opened, child, parent };
}

test("only recognizes the parent bridge, exact name, native archive and a matching persistence ack", () => {
    const { child, parent, messages, saves, opened } = bridge(true);
    assert.deepEqual(opened, ["Original.figcraft"]);
    child("figcraft:save", { name: "Original.fig", bytes: archive, id: "save-1" });
    child("figcraft:save", { name: "Different.figcraft", bytes: archive, id: "save-1" });
    child("figcraft:save", { name: "Original.figcraft", bytes: new ArrayBuffer(16), id: "save-1" });
    assert.equal(messages.filter(message => message.type === "acloud:save-bytes").length, 0);
    child("figcraft:save", { name: "Original.figcraft", bytes: archive, id: "save-2" });
    assert.equal(messages.find(message => message.type === "acloud:save-bytes").requestId, "save-2");
    parent({ type: "acloud:saved", requestId: "save-2" }, {});
    parent({ type: "acloud:saved", requestId: "save-1" });
    assert.deepEqual(saves, []);
    parent({ type: "acloud:saved", requestId: "save-2" });
    assert.deepEqual(saves, ["save-2"]);
});

test("supports separate downloads without permitting the next save to overwrite the original Drive file", () => {
    const { child, parent, messages, saves } = bridge(true);
    child("figcraft:save", { name: "Copy.figcraft", bytes: archive, id: "save-1", saveAs: true });
    assert.equal(messages.find(message => message.type === "acloud:design-download").requestId, "save-1");
    assert.deepEqual(saves, []);
    parent({ type: "acloud:design-downloaded", requestId: "save-1" });
    assert.deepEqual(saves, ["save-1"]);
    child("figcraft:save", { name: "Original.figcraft", bytes: archive, id: "save-2" });
    assert.equal(messages.some(message => message.type === "acloud:save-bytes"), false);
    assert.equal(messages.filter(message => message.type === "acloud:design-download").at(-1).requestId, "save-2");
});

test("read-only cannot persist its original; exports are download-only and Figma export is not hooked", () => {
    const { child, messages } = bridge(false);
    child("figcraft:save", { name: "Original.figcraft", bytes: archive, id: "save-1" });
    child("figcraft:save", { name: "Export.fig", bytes: archive });
    child("figcraft:save", { name: "Export.png", bytes: archive });
    assert.equal(messages.some(message => message.type === "acloud:save-bytes"), false);
    assert.deepEqual(messages.filter(message => message.type === "acloud:design-download").map(message => message.name), ["Export.png"]);
});

test("opening a Figma original from Drive is always copy-only, even if a host claims it can edit", () => {
    const { child, messages, opened } = bridge(true, "Original.fig");
    assert.deepEqual(opened, ["Original.fig"]);
    child("figcraft:save", { name: "Original.fig", bytes: archive, id: "save-1" });
    child("figcraft:save", { name: "Original.figcraft", bytes: archive, id: "save-2" });
    assert.equal(messages.some(message => message.type === "acloud:save-bytes"), false);
    assert.equal(messages.find(message => message.type === "acloud:design-download").requestId, "save-2");
});
