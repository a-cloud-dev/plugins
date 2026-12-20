import { test } from "node:test";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";

const { chromium } = await import(process.env.PLAYWRIGHT_MODULE ?? "playwright");
const editor = await readFile(new URL("../assets/editor.html", import.meta.url));
const blank = await readFile(new URL("../assets/blank.figcraft", import.meta.url));
const csp = "sandbox allow-scripts; default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval' blob:; style-src 'unsafe-inline'; img-src data: blob:; font-src data:; connect-src 'none'";
test("authors, previews, exports, and reopens a design in the packaged editor", { timeout: 180_000 }, async () => {
    const browser = await chromium.launch({
        executablePath: process.env.E2E_CHROMIUM,
        args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", ...(process.env.E2E_LOW_MEMORY ? ["--single-process", "--no-zygote"] : [])],
    });
    const server = createServer((request, response) => {
        if (request.url?.startsWith("/editor")) {
            response.writeHead(200, {
                "Content-Type": "text/html",
                "Content-Security-Policy": csp,
            }).end(editor);
            return;
        }
        response.writeHead(200, { "Content-Type": "text/html" }).end(`<!doctype html>
            <style>body{margin:0}iframe{display:block;width:100vw;height:100vh;border:0}</style>
            <iframe sandbox="allow-scripts" src="/editor?webgl"></iframe>
            <script>
                window.messages=[];
                window.editorMessage=message=>document.querySelector("iframe").contentWindow.postMessage(message,"*");
                addEventListener("message",event=>{if(event.source===document.querySelector("iframe").contentWindow) messages.push(event.data)});
            </script>`);
    });
    await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
    try {
        const url = `http://127.0.0.1:${server.address().port}`;
        const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
        const outsideRequests = [];
        page.on("request", request => { if (!request.url().startsWith(url)) outsideRequests.push(request.url()); });
        await page.goto(url);
        await page.waitForFunction(() => window.messages.some(message => message.type === "acloud:ready"));
        const frame = page.frames()[1];
        assert.equal(await frame.evaluate(() => self.origin), "null");
        const load = (field, canEdit, name = "Team.figcraft") => page.evaluate(({ bytes, editable, name: filename }) => window.editorMessage({
            type: "acloud:init", name: filename, mime: "application/vnd.figcraft+zip", canEdit: editable,
            bytes: Uint8Array.from(bytes).buffer,
        }), { bytes: [...field], editable: canEdit, name });
        await load(blank, true);
        await frame.waitForFunction(async () => JSON.stringify(await window.figcraft?.docInspect().catch(() => null)).includes("Page 1"));
        const execute = (command, params = {}) => frame.evaluate(([command, params]) => window.figcraft.execute(command, params), [command, params]);
        const create = async (type, name, props = {}) => (await execute("node.create", { type, name, ...props })).id;
        const node = async (id, current = frame) => current.evaluate(id => window.figcraft.request("node.get", { id, depth: 0 }), id);
        const outer = await create("frame", "Harbor home", { x: 0, y: 0, width: 320, height: 280, props: { fill: "#f7f9ff" } });
        const inner = await create("frame", "Navigation row", { parent: outer, width: 240, height: 80 });
        const button = await create("rectangle", "Next", { parent: inner, x: 0, y: 0, width: 145, height: 52, props: { fill: "#2780ff" } });
        const second = await create("frame", "Harbor detail", { x: 480, y: 0, width: 320, height: 220, props: { fill: "#ff9d42" } });
        await execute("text.create", { parent: second, text: "Tide forecast", x: 50, y: 60, props: { fontSize: 24 } });
        const line = (await execute("vector.create", { name: "Wave", points: [[0, 0], [30, 30], [60, 0]], closed: true, parent: inner })).id;
        await execute("layout.add", { ids: [inner], direction: "horizontal" });
        await execute("node.set", { ids: [inner], props: { gap: 16, padding: 12 } });
        await execute("layout.add", { ids: [outer], direction: "vertical" });
        await execute("node.set", { ids: [outer], props: { gap: 20, padding: 24 } });
        await execute("variable.createCollection", { name: "Harbor tokens" });
        await execute("variable.create", { collection: "Harbor tokens", name: "actionWidth", type: "number", value: 100 });
        await execute("variable.bind", { ids: [button], field: "width", variable: "actionWidth" });
        const initialWidth = (await node(button)).width;
        await execute("variable.set", { variable: "actionWidth", value: 172 });
        const finalButton = await node(button);
        assert.match(finalButton.boundVariables.width, /^VariableID:/);
        assert.equal(initialWidth, 100);
        assert.equal(finalButton.width, 172);
        const rect = await create("rectangle", "Harbor button", { x: 0, y: 340, width: 140, height: 40 });
        const component = (await execute("component.create", { ids: [rect] })).id;
        const variant = (await execute("component.addVariant", { id: component })).id;
        const instance = (await execute("instance.create", { component, x: 170, y: 340 })).id;
        await execute("instance.setProperties", { ids: [instance], properties: { "Property 1": "Variant2" } });
        assert.equal((await node(instance)).mainComponent, variant);
        const layout = await node(outer);
        const nested = await node(inner);
        assert.equal(layout.type, "FRAME");
        assert.equal(layout.layout.mode, "vertical");
        assert.equal(nested.layout.mode, "horizontal");
        assert.equal(nested.layout.gap, 16);
        assert.equal(finalButton.absoluteBounds.x, layout.absoluteBounds.x + 24 + 12);
        const originalPath = await node(line);
        assert.equal(originalPath.type, "VECTOR");
        assert.equal(originalPath.vertices, 3);
        await execute("node.set", { ids: [line], props: { width: 79 } });
        assert.equal((await node(line)).width, 79);
        const png = Buffer.from((await execute("file.export", { format: "png", scale: 1, ids: [outer] })).data, "base64");
        assert.equal(png.subarray(0, 8).toString("hex"), "89504e470d0a1a0a");
        assert.equal(png.readUInt32BE(16), (await node(outer)).width);
        const svg = Buffer.from((await execute("file.export", { format: "svg", ids: [line] })).data, "base64").toString();
        assert.match(svg, /<svg/);
        assert.match(svg, /<path/);
        await execute("proto.interaction.add", { id: button, action: { type: "navigate", dest: second } });
        await execute("proto.flow.add", { start: outer, name: "Main" });
        const ph = await execute("file.exportPrototypeHtml");
        const html = Buffer.from(ph.data, "base64").toString();
        assert.match(html, /Harbor detail/);
        const startPresenter = async (target) => {
            await target.evaluate(start => window.figcraft.execute("proto.present", { start }), outer);
            await target.waitForFunction(async id => (await window.figcraft.uiInspect())?.presenter?.hotspots?.some(h => h.id === id), button);
            const player = await target.evaluate(() => window.figcraft.uiInspect());
            assert.equal(player.presenter.current, outer);
            const [x0, y0, x1, y1] = player.presenter.hotspots.find(h => h.id === button).rect;
            await page.mouse.click((x0 + x1) / 2, (y0 + y1) / 2);
            await target.waitForFunction(async id => (await window.figcraft.uiInspect())?.presenter?.current === id, second);
            assert.deepEqual((await target.evaluate(() => window.figcraft.uiInspect())).presenter.history, [outer]);
        };
        await page.evaluate(() => window.editorMessage({ type: "acloud:request-save" }));
        await page.waitForFunction(() => window.messages.some(m => m.type === "acloud:save-bytes"));
        const bytes = await page.evaluate(() => [...new Uint8Array(window.messages.find(m => m.type === "acloud:save-bytes").bytes)]);
        assert.equal(Buffer.from(bytes).readUInt32LE(0), 0x04034b50);
        await page.reload();
        await page.waitForFunction(() => window.messages.some(m => m.type === "acloud:ready"));
        await load(bytes, true);
        const reloaded = page.frames()[1];
        await reloaded.waitForFunction(async () => JSON.stringify(await window.figcraft?.docInspect().catch(() => null)).includes("Harbor home"));
        assert.equal((await node(button, reloaded)).width, 172);
        assert.equal((await node(line, reloaded)).width, 79);
        assert.equal((await node(instance, reloaded)).mainComponent, variant);
        assert.equal((await node(inner, reloaded)).layout.mode, "horizontal");
        assert.match((await node(button, reloaded)).boundVariables.width, /^VariableID:/);
        await startPresenter(reloaded);
        assert.deepEqual(outsideRequests, []);
    } finally {
        await browser.close();
        await new Promise(resolve => server.close(resolve));
    }
});
