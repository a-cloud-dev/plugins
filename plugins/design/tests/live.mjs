import { test } from "node:test";
import { execFileSync, spawn } from "node:child_process";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";

const authority = process.env.FIGCRAFT_TEST_SERVER;
const editor = new URL("../assets/editor.html", import.meta.url);
const blank = fileURLToPath(new URL("../assets/blank.figcraft", import.meta.url));
const csp = "sandbox allow-scripts; default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval' blob:; style-src 'unsafe-inline'; img-src data: blob:; font-src data:; connect-src 'none'";
const listening = server => new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
const end = server => new Promise(resolve => server.close(resolve));

// The fixture substitutes server-generated grants for the sentinel Hello only. The real
// a.cloud authority performs that binding in Rust; no token is sent to the sandbox here.
function parentHarness(serverUri, file, token, identity) {
  window.messages = [];
  window.droppedOnce = false;
  window.relayCount = 0;
  let active;
  const frame = document.querySelector("iframe");
  window.sendToEditor = data => frame.contentWindow.postMessage(data, "*");
  window.dropTransport = () => { window.droppedOnce = true; active?.close(); };
  addEventListener("message", event => {
    if (event.source !== frame.contentWindow || event.origin !== "null") return;
    if (event.data.type !== "acloud:design-live:connect") {
      window.messages.push(event.data);
      return;
    }
    const { port1, port2 } = new MessageChannel();
    const socket = new WebSocket(serverUri);
    active = socket;
    window.relayCount++;
    socket.binaryType = "arraybuffer";
    socket.onopen = () => port1.postMessage({ type: "open" });
    socket.onerror = () => port1.postMessage({ type: "error" });
    socket.onclose = ({ code }) => port1.postMessage({ type: "close", code });
    socket.onmessage = ({ data: bytes }) => port1.postMessage({ type: "message", bytes }, [bytes]);
    let first = true;
    const utf8 = new TextEncoder();
    const bytesOf = text => {
      const bytes = utf8.encode(text);
      if (bytes.length > 127) throw Error("Unexpected test value");
      return [bytes.length, ...bytes];
    };
    port1.onmessage = ({ data }) => {
      if (data.type === "close") { socket.close(); port1.close(); return; }
      if (!first) { socket.send(data.bytes); return; }
      first = false;
      const frame = new Uint8Array(data.bytes);
      if (frame[0] !== 1 || frame[1] !== 0 || frame[2] !== 2) throw Error("Expected FigCraft 0.21 Hello");
      let offset = 3;
      for (const sentinel of ["drive", "host-managed-0000"]) {
        const length = frame[offset++];
        if (new TextDecoder().decode(frame.subarray(offset, offset + length)) !== sentinel) throw Error("Expected sentinel ID");
        offset += length;
      }
      offset += 1 + frame[offset]; // replace the untrusted display name too
      socket.send(Uint8Array.from([...frame.slice(0, 3), ...bytesOf(file), ...bytesOf(token), ...bytesOf(identity), ...frame.slice(offset)]));
    };
    frame.contentWindow.postMessage({ type: "acloud:design-live:channel", requestId: event.data.requestId }, "*", [port2]);
  });
}

test("two actual opaque FigCraft iframes collaborate via the Drive channel with a pinned upstream authority", {
  skip: !authority && "Set FIGCRAFT_TEST_SERVER to the verified FigCraft v0.21.0 server binary",
  timeout: 120_000,
}, async t => {
  const { chromium } = await import(process.env.PLAYWRIGHT_MODULE ?? "playwright");
  const directory = await mkdtemp(join(tmpdir(), "figcraft-live-"));
  let daemon;
  let parent;
  const browsers = [];
  t.after(async () => {
    await Promise.all(browsers.map(browser => browser.close()));
    if (parent) await end(parent);
    if (daemon?.pid && daemon.exitCode === null && daemon.signalCode === null) {
      await new Promise(resolve => { daemon.once("exit", resolve); daemon.kill(); });
    }
    await rm(directory, { recursive: true, force: true });
  });
  const probe = createServer();
  await listening(probe);
  const authorityPort = probe.address().port;
  await end(probe);
  const flags = ["--data", directory, "--listen", "127.0.0.1:" + authorityPort];
  const seeded = execFileSync(authority, ["files", "add", blank, "--name", "Team", ...flags], { encoding: "utf8" });
  const invites = [...seeded.matchAll(/figcraft:\/\/[^\s]+/g)].map(match => new URL(match[0]));
  assert.equal(invites.length, 2, "authority generated independent edit and view grants");
  const [edit, view] = invites;
  const serverUri = "ws://127.0.0.1:" + authorityPort + "/";
  daemon = spawn(authority, flags, { stdio: process.env.FIGCRAFT_TEST_DEBUG ? "inherit" : "ignore" });
  await new Promise((resolve, reject) => {
    const until = Date.now() + 10_000;
    const check = () => fetch("http://127.0.0.1:" + authorityPort + "/healthz").then(response => {
      if (!response.ok) throw Error("Authority unhealthy");
      resolve();
    }).catch(error => Date.now() >= until ? reject(error) : setTimeout(check, 100));
    check();
  });
  const html = await readFile(editor);
  parent = createServer((request, response) => {
    if (request.url?.startsWith("/editor")) {
      response.writeHead(200, { "Content-Type": "text/html", "Content-Security-Policy": csp }).end(html);
      return;
    }
    const label = request.url === "/ada" ? "Ada" : request.url === "/ben" ? "Ben" : "Kim";
    const grant = label === "Kim" ? view : edit;
    const args = [serverUri, grant.searchParams.get("file"), grant.searchParams.get("token"), label];
    response.writeHead(200, { "Content-Type": "text/html" }).end(`<!doctype html>
      <style>body{margin:0}iframe{display:block;width:100vw;height:100vh;border:0}</style>
      <iframe sandbox="allow-scripts" src="/editor?webgl"></iframe>
      <script>(${parentHarness.toString()})(...${JSON.stringify(args)});</script>`);
  });
  await listening(parent);
  const client = async label => {
    const browser = await chromium.launch({
      executablePath: process.env.E2E_CHROMIUM,
      args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--num-raster-threads=1"],
    });
    browsers.push(browser);
    const page = await browser.newPage({ viewport: { width: 850, height: 600 } });
    page.on("websocket", ws => assert.equal(ws.url(), serverUri));
    if (process.env.FIGCRAFT_TEST_DEBUG) {
      page.on("console", event => console.log(label, event.type(), event.text()));
      page.on("pageerror", error => console.log(label, String(error)));
    }
    await page.goto(`http://127.0.0.1:${parent.address().port}/${label}`);
    await page.waitForFunction(() => window.messages.some(message => message.type === "acloud:ready"));
    await page.evaluate(() => window.sendToEditor({
      type: "acloud:init", name: "Team.figcraft", bytes: new ArrayBuffer(0),
      canEdit: true, designLive: true,
    }));
    const frame = page.frames()[1];
    assert.equal(await frame.evaluate(() => self.origin), "null");
    await page.waitForFunction(() => window.messages.some(message => message.type === "acloud:design-live:status" && message.status !== "connecting"));
    const statuses = await page.evaluate(() => window.messages.filter(message => message.type === "acloud:design-live:status"));
    const diagnostic = await frame.evaluate(async () => {
      const current = await window.figcraft.execute("collab.peers", {});
      return { status: current.status, sessions: current.sessions?.map(({ session, status, reason }) => ({ session, status, reason })) };
    });
    assert.equal(statuses.at(-1)?.status, "live", JSON.stringify({ statuses, diagnostic }));
    return { browser, page, frame };
  };
  const ada = await client("ada");
  const ben = await client("ben");
  const rectangle = (name, client) => client.frame.evaluate(label => window.figcraft.execute("node.create", {
    type: "rectangle", name: label, x: 50, y: 70, width: 120, height: 80,
  }), name);
  const sees = (name, client) => client.frame.waitForFunction(async label =>
    JSON.stringify(await window.figcraft?.docInspect().catch(() => null)).includes(label), name);
  await rectangle("Ada's rectangle", ada);
  await sees("Ada's rectangle", ben);
  await rectangle("Ben's rectangle", ben);
  await sees("Ben's rectangle", ada);
  await ben.page.evaluate(() => window.dropTransport());
  await ben.page.waitForFunction(() => window.relayCount >= 2);
  await rectangle("Ada's reconnect rectangle", ada);
  await sees("Ada's reconnect rectangle", ben);
  await ben.browser.close();
  const kim = await client("kim");
  await sees("Ben's rectangle", kim);
  await assert.rejects(rectangle("Viewer must not edit", kim));
  await ada.page.evaluate(() => window.sendToEditor({ type: "acloud:request-save" }));
  await ada.page.waitForFunction(() => window.messages.some(message => message.type === "acloud:design-download"));
  assert.equal(await ada.page.evaluate(() => window.messages.some(message => message.type === "acloud:save-bytes")), false);
});
