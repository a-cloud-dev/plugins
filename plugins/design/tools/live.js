// FigCraft's pinned wasm-bindgen constructor is the only caller. This is a fixed
// forwarding capability, not a WebSocket polyfill or a general network proxy.
const driveLiveEndpoint = "wss://design-drive.invalid:443/";
const driveLiveInvite = driveLiveEndpoint + "?file=drive&token=host-managed-0000";
const driveLiveFrameLimit = 32 * 1024 * 1024;

function createDriveLive(hostWindow = window) {
  let enabled = false;
  let active = null;
  let sequence = 0;
  const parentWindow = hostWindow.parent;

  hostWindow.addEventListener("message", event => {
    const message = event.data;
    if (event.source !== parentWindow || message?.type !== "acloud:design-live:channel") return;
    const port = event.ports?.[0];
    if (!active || active.requestId !== message.requestId || !port || active.port) {
      port?.close();
      return;
    }
    active.attach(port);
  });

  hostWindow.addEventListener("pagehide", () => active?.close());

  class DriveSocket extends EventTarget {
    readyState = 0;
    requestId = "design-live-" + ++sequence;

    constructor(url) {
      super();
      if (!enabled || url !== driveLiveEndpoint || active !== null) {
        throw new DOMException("Design only connects to this Drive file.", "SecurityError");
      }
      active = this;
      this.deadline = hostWindow.setTimeout(() => this.finish(1006), 15_000);
      parentWindow.postMessage({ type: "acloud:design-live:connect", requestId: this.requestId }, "*");
    }

    attach(port) {
      this.port = port;
      port.onmessageerror = () => this.finish(1006);
      port.onmessage = event => {
        const message = event.data;
        if (message?.type === "open" && this.readyState === 0) {
          this.readyState = 1;
          hostWindow.clearTimeout(this.deadline);
          this.onopen?.(new Event("open"));
        } else if (message?.type === "message" && this.readyState === 1) {
          if (!(message.bytes instanceof ArrayBuffer) || !message.bytes.byteLength || message.bytes.byteLength > driveLiveFrameLimit) {
            this.finish(1009);
            return;
          }
          this.onmessage?.(new MessageEvent("message", { data: message.bytes }));
        } else if (message?.type === "error" || message?.type === "close") {
          const code = message.code;
          this.finish(Number.isInteger(code) && code >= 1000 && code <= 4999 ? code : 1006);
        }
      };
    }

    send(view) {
      if (this.readyState !== 1 || !(view instanceof Uint8Array) || !view.byteLength || view.byteLength > driveLiveFrameLimit) {
        throw new DOMException("Design live frame is unavailable.", "InvalidStateError");
      }
      // Never transfer the WASM heap. Own the exact frame, independent of later writes/growth.
      const bytes = view.slice().buffer;
      this.port.postMessage({ type: "send", bytes }, [bytes]);
    }

    close() {
      this.finish(1000);
    }

    finish(code) {
      if (this.readyState === 3) return;
      this.readyState = 3;
      hostWindow.clearTimeout(this.deadline);
      if (this.port) {
        this.port.postMessage({ type: "close" });
        this.port.close();
        this.port = null;
      }
      active = null;
      this.onclose?.(new CloseEvent("close", { code }));
    }
  }

  return { DriveSocket, enable: () => { enabled = true; } };
}
