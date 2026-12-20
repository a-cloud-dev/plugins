import { test } from "node:test";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";

const { chromium } = await import(process.env.PLAYWRIGHT_MODULE ?? "playwright");
const editor = await readFile(new URL("../assets/editor.html", import.meta.url));
const sourcePath = process.env.FIGCRAFT_REAL_FIG ?? new URL("./fixtures/Feather.Icons.v4.29.0.fig", import.meta.url);
const original = await readFile(sourcePath);
const csp = "sandbox allow-scripts; default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval' blob:; style-src 'unsafe-inline'; img-src data: blob:; font-src data:; connect-src 'none'";
test("imports a real Figma local export without overwriting it", { timeout: 180_000 }, async () => {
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

        await load(original, true, "Feather.Icons.v4.29.0.fig");
        await frame.waitForFunction(async () => (await window.figcraft?.uiInspect().catch(() => null))?.importReport?.name === "Feather.Icons.v4.29.0");
        const result = await frame.evaluate(async () => {
            const api = window.figcraft;
            const found = await api.execute("node.find", { name: "activity" });
            const icon = await api.request("node.get", { id: found.ids[0], depth: 2 });
            const report = (await api.uiInspect()).importReport;
            await api.execute("node.set", { ids: [icon.id], props: { name: "Icon=activity acceptance edit" }});
            return { icon, report };
        });
        assert.equal(result.report.pages, 2);
        assert.equal(result.report.layers, 1082);
        assert.deepEqual(result.report.warnings, ["vectors without geometry are empty (×4)"]);
        assert.equal(result.icon.name, "Icon=activity");
        assert.equal(result.icon.type, "COMPONENT");
        assert.ok(result.icon.children.some(layer => layer.type === "VECTOR" && layer.vertices > 0 || layer.children?.some(child => child.type === "VECTOR" && child.vertices > 0)),
            "icon must contain editable vector geometry");
        await page.evaluate(() => window.editorMessage({ type: "acloud:request-save" }));
        await page.waitForFunction(() => window.messages.some(m => m.type === "acloud:design-download"), undefined, {timeout: 20000});
        const copy = await page.evaluate(() => {
            const m = window.messages.find(m => m.type === "acloud:design-download");
            return { name: m.name, bytes: [...new Uint8Array(m.bytes)] };
        });
        assert.match(copy.name, /\.figcraft$/);
        assert.equal(Buffer.from(copy.bytes).readUInt32LE(0), 0x04034b50);
        assert.deepEqual(await readFile(sourcePath), original);
        assert.equal(await page.evaluate(() => window.messages.some(m => m.type === "acloud:save-bytes")), false);
        await page.reload();
        await page.waitForFunction(() => window.messages.some(m => m.type === "acloud:ready"));
        await load(copy.bytes, true, copy.name);
        await page.frames()[1].waitForFunction(async id => {
            const icon = await window.figcraft?.request("node.get", { id, depth: 0 }).catch(() => null);
            return icon?.name === "Icon=activity acceptance edit" && icon.type === "COMPONENT";
        }, result.icon.id);
        assert.deepEqual(outsideRequests, []);
    } finally {
        await browser.close();
        await new Promise(resolve => server.close(resolve));
    }
});
