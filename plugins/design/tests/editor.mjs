import { test } from "node:test";
import { createServer } from "node:http";
import { readFile, writeFile } from "node:fs/promises";
import assert from "node:assert/strict";

const { chromium } = await import(process.env.PLAYWRIGHT_MODULE ?? "playwright");
const editor = await readFile(new URL("../assets/editor.html", import.meta.url));
const blank = await readFile(new URL("../assets/blank.figcraft", import.meta.url));
const csp = "sandbox allow-scripts; default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval' blob:; style-src 'unsafe-inline'; img-src data: blob:; font-src data:; connect-src 'none'";
const fixture = await readFile(process.env.FIGCRAFT_TEST_FIG ?? new URL("./fixtures/northstar.fig", import.meta.url));

test("loads the real FigCraft engine inside the opaque Drive sandbox and saves a verified edit", { timeout: 90_000 }, async () => {
    const browser = await chromium.launch({
        executablePath: process.env.E2E_CHROMIUM,
        args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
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
        await page.waitForFunction(() => window.messages.some(message => message.type === "acloud:design-opened"));
        await frame.waitForFunction(async () => JSON.stringify(await window.figcraft?.docInspect().catch(() => null) ?? null).includes("Page 1"));
        const shape = await frame.evaluate(() => window.figcraft.execute("node.create", {
            type: "rectangle", name: "Integrated design rectangle", x: 50, y: 70, width: 240, height: 150,
        }));
        assert(shape);
        await page.waitForFunction(() => window.messages.some(message => message.type === "acloud:dirty" && message.dirty === true));
        await page.evaluate(() => window.editorMessage({ type: "acloud:request-save" }));
        await page.waitForFunction(() => window.messages.some(message => message.type === "acloud:save-bytes"));
        const saved = await page.evaluate(() => {
            const save = window.messages.find(message => message.type === "acloud:save-bytes");
            return { id: save.requestId, bytes: [...new Uint8Array(save.bytes)] };
        });
        assert.match(saved.id, /^save-/);
        assert.equal(Buffer.from(saved.bytes).readUInt32LE(0), 0x04034b50);
        await page.evaluate(() => window.editorMessage({ type: "acloud:saved", requestId: "wrong-save", revision: "wrong" }));
        const afterWrong = await frame.evaluate(() => window.figcraft.uiInspect());
        assert(afterWrong);
        const dirtyBeforeAcknowledgement = await page.evaluate(() => window.messages.filter(message => message.type === "acloud:dirty").at(-1)?.dirty);
        assert.equal(dirtyBeforeAcknowledgement, true);
        await page.evaluate(id => window.editorMessage({ type: "acloud:saved", requestId: id, revision: "new" }), saved.id);
        await page.waitForFunction(() => window.messages.filter(message => message.type === "acloud:dirty").at(-1)?.dirty === false);
        await page.reload();
        await page.waitForFunction(() => window.messages.some(message => message.type === "acloud:ready"));
        await load(saved.bytes, false);
        await page.waitForFunction(() => Boolean(document.querySelector("iframe")));
        const reloaded = page.frames()[1];
        let reopened;
        for (let attempt = 0; attempt < 30; attempt++) {
            const result = await reloaded.evaluate(() => window.figcraft.docInspect().catch(() => null));
            if (JSON.stringify(result).includes("Integrated design rectangle")) { reopened = result; break; }
            await new Promise(resolve => setTimeout(resolve, 100));
        }
        assert(reopened, "saved document reopens with the edited layer");
        await reloaded.evaluate(() => window.figcraft.execute("node.create", { type: "rectangle", name: "Local only" }));
        await page.evaluate(() => window.editorMessage({ type: "acloud:request-save" }));
        await new Promise(resolve => setTimeout(resolve, 250));
        assert.equal(await page.evaluate(() => messages.some(message => message.type === "acloud:save-bytes")), false);
        {
            await page.reload();
            await page.waitForFunction(() => window.messages.some(message => message.type === "acloud:ready"));
            await load(fixture, true, "northstar.fig");
            await page.waitForFunction(() => window.messages.some(message => message.type === "acloud:design-opened"));
            const importFrame = page.frames()[1];
            await importFrame.waitForFunction(async () => {
                const state = await window.figcraft?.docInspect().catch(() => null);
                return Boolean(state?.name || state?.page || state?.pages?.length);
            });
            await page.evaluate(() => window.editorMessage({ type: "acloud:request-save" }));
            await page.waitForFunction(() => window.messages.some(message => message.type === "acloud:design-download"));
            const copy = await page.evaluate(() => {
                const download = window.messages.find(message => message.type === "acloud:design-download");
                return { name: download.name, id: download.requestId, bytes: [...new Uint8Array(download.bytes)] };
            });
            assert.match(copy.name, /\.figcraft$/);
            assert.match(copy.id, /^save-/);
            assert.equal(Buffer.from(copy.bytes).readUInt32LE(0), 0x04034b50);
            assert.notDeepEqual(Buffer.from(copy.bytes), fixture, "Figma import is a separate native archive");
            assert.equal(await page.evaluate(() => messages.some(message => message.type === "acloud:save-bytes")), false);
        }
        if (process.env.FIGCRAFT_TEST_SCREENSHOT) {
            await writeFile(process.env.FIGCRAFT_TEST_SCREENSHOT, await page.screenshot());
        }
        assert.deepEqual(outsideRequests, []);
    } finally {
        await browser.close();
        await new Promise(resolve => server.close(resolve));
    }
});
