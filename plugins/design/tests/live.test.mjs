import { test } from "node:test";
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { runInThisContext } from "node:vm";

const source = await readFile(new URL("../tools/live.js", import.meta.url), "utf8");
const { createDriveLive, driveLiveEndpoint } = runInThisContext(
  `(function(){ ${source}; return { createDriveLive, driveLiveEndpoint }; })()`,
);
const port = () => ({
  closed: false,
  sent: [],
  postMessage(data) { this.sent.push(data); },
  close() { this.closed = true; },
  receive(data) { this.onmessage({ data }); },
});

test("only opens the exact Drive capability after init, with single source-matched transport", () => {
  const host = new EventTarget();
  const messages = [];
  host.parent = { postMessage: message => messages.push(message) };
  host.setTimeout = setTimeout;
  host.clearTimeout = clearTimeout;
  const { DriveSocket, enable } = createDriveLive(host);
  const channel = (requestId, from, transferredPort) => host.dispatchEvent(Object.assign(new Event("message"), {
    source: from, ports: [transferredPort], data: { type: "acloud:design-live:channel", requestId },
  }));
  assert.throws(() => new DriveSocket(driveLiveEndpoint), { name: "SecurityError" });
  enable();
  assert.throws(() => new DriveSocket("wss://example.test/"), { name: "SecurityError" });
  assert.throws(() => new DriveSocket(driveLiveEndpoint + "?target=arbitrary"), { name: "SecurityError" });
  const session = new DriveSocket(driveLiveEndpoint);
  assert.throws(() => new DriveSocket(driveLiveEndpoint), { name: "SecurityError" });
  assert.deepEqual(messages, [{ type: "acloud:design-live:connect", requestId: session.requestId }]);
  const impostor = port();
  channel(session.requestId, {}, impostor);
  assert.equal(session.port, undefined);
  const mismatched = port();
  channel("wrong", host.parent, mismatched);
  assert.equal(mismatched.closed, true);
  assert.equal(session.port, undefined);
  const granted = port();
  channel(session.requestId, host.parent, granted);
  assert.throws(() => session.send(Uint8Array.of(1)), { name: "InvalidStateError" });
  granted.receive({ type: "open" });
  const heapSlice = Uint8Array.of(1, 2, 3, 4).subarray(1, 3);
  session.send(heapSlice);
  heapSlice.fill(9);
  assert.deepEqual([...new Uint8Array(granted.sent[0].bytes)], [2, 3]);
  let received;
  session.onmessage = event => { received = event.data; };
  granted.receive({ type: "message", bytes: Uint8Array.of(5).buffer });
  assert.deepEqual([...new Uint8Array(received)], [5]);
  granted.receive({ type: "message", bytes: "text is not accepted" });
  assert.equal(session.readyState, 3);
  assert.equal(granted.closed, true);
  const next = new DriveSocket(driveLiveEndpoint);
  assert.notEqual(next.requestId, session.requestId);
  next.close();
});
