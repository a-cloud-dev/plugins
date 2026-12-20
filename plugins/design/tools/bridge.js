function connectDrive(canvas, hostWindow = window, designLive) {
  const parentWindow = hostWindow.parent;
  const maxBytes = 32 * 1024 * 1024;
  const nativeName = name => typeof name === "string" && /\.figcraft$/i.test(name);
  const bytesOk = bytes => bytes instanceof ArrayBuffer && bytes.byteLength > 0 && bytes.byteLength <= maxBytes;
  const nativeBytes = bytes => {
    if (!bytesOk(bytes) || bytes.byteLength < 4) return false;
    return new DataView(bytes).getUint32(0, true) === 0x04034b50;
  };
  const emit = (type, fields = {}, transfer = []) => parentWindow.postMessage({ type, ...fields }, "*", transfer);
  const dispatch = (type, detail) => canvas.dispatchEvent(new CustomEvent(type, { detail }));
  const toast = message => emit("acloud:toast", { message });

  let ready = false;
  let initialized = false;
  let originalName;
  let canEdit = false;
  let importMode = false;
  let mayOverwriteOriginal = true;
  let pending;
  let pendingCopy;
  let liveCopySequence = 0;
  let liveMode = false;
  let loadFinished = false;
  const bootTimeout = hostWindow.setTimeout?.(() => failLoad(), 35_000);

  function failLoad() {
    if (loadFinished) return;
    loadFinished = true;
    emit("acloud:design-load-failed");
  }

  async function watchFileOpen() {
    // The pinned host API opens as a real user action (including Figma import reports) but
    // doesn't signal completion. The editor starts with no tabs in host mode.
    const cutoff = Date.now() + 30_000;
    while (!loadFinished && Date.now() < cutoff) {
      const tabs = await hostWindow.figcraft.execute("doc.list", {}).catch(() => null);
      if (Array.isArray(tabs) && tabs.length !== 0) {
        if (!loadFinished) {
          loadFinished = true;
          emit("acloud:design-opened");
        }
        return;
      }
      await new Promise(resolve => hostWindow.setTimeout(resolve, 250));
    }
    failLoad();
  }

  async function watchLive(session) {
    let lastStatus;
    let lastPending;
    let failures = 0;
    let hasConnected = false;
    while (true) {
      let state;
      try {
        state = await hostWindow.figcraft.execute("collab.peers", {});
        failures = 0;
      } catch {
        if (++failures >= 3) {
          emit("acloud:design-live:status", { status: "failed" });
          return;
        }
      }
      if (state) {
        const active = state.sessions?.find(item => item.session === session);
        const status = active?.status ?? "failed";
        const pending = active?.upload?.changes > 0;
        if (status === "live") hasConnected = true;
        if (status !== lastStatus || pending !== lastPending) {
          emit("acloud:design-live:status", { status, pending, hasConnected });
          lastStatus = status;
          lastPending = pending;
        }
        if (!active || status === "failed") return;
      }
      await new Promise(resolve => hostWindow.setTimeout(resolve, 750));
    }
  }

  async function downloadLiveCopy() {
    // Serialization alone does not mark the upstream tab saved or attach it to a new
    // local cache. The authority continues to own the live revision after the download.
    const requestId = "live-copy-" + ++liveCopySequence;
    pendingCopy = requestId;
    try {
      const { name, data } = await hostWindow.figcraft.execute("file.saveAs", { data: true });
      const bytes = Uint8Array.fromBase64(data).buffer;
      if (!nativeName(name) || !nativeBytes(bytes)) throw new Error("Copy exceeds the native file limit");
      emit("acloud:design-download", { name, bytes, requestId }, [bytes]);
    } catch {
      pendingCopy = undefined;
      toast("Design could not download this document.");
    }
  }

  canvas.addEventListener("figcraft:ready", () => {
    if (!ready) {
      ready = true;
      hostWindow.clearTimeout?.(bootTimeout);
      if (!loadFinished) emit("acloud:ready");
    }
  });
  canvas.addEventListener("figcraft:dirty", event => {
    if (initialized && !liveMode && (canEdit || importMode) && typeof event.detail?.dirty === "boolean") {
      emit("acloud:dirty", { dirty: event.detail.dirty });
    }
  });
  canvas.addEventListener("figcraft:failed", event => {
    if (!ready && !event.detail?.id) failLoad();
    if (event.detail?.id === pendingCopy) pendingCopy = undefined;
    if (event.detail?.id && event.detail.id === pending) {
      pending = undefined;
      emit("acloud:dirty", { dirty: true });
    }
  });
  canvas.addEventListener("figcraft:save", event => {
    const { name, bytes, id, saveAs } = event.detail ?? {};
    if (!initialized || !bytesOk(bytes) || typeof name !== "string") return;
    if (id === undefined) {
      if (/\.(?:png|jpe?g|webp|svg|pdf)$/i.test(name)) emit("acloud:design-download", { name, bytes }, [bytes]);
      return;
    }
    if (typeof id !== "string" || !nativeName(name) || !nativeBytes(bytes)) return;
    if (liveMode && !saveAs) return;
    if (saveAs || !mayOverwriteOriginal) {
      if (pending || pendingCopy) {
        toast("Wait for the current Design save to finish.");
        return;
      }
      pendingCopy = id;
      emit("acloud:design-download", { name, bytes, requestId: id }, [bytes]);
      return;
    }
    if (!canEdit || name !== originalName) return;
    if (pending || pendingCopy) {
      toast("Wait for the current Drive save to finish.");
      return;
    }
    pending = id;
    emit("acloud:save-bytes", { bytes, requestId: id }, [bytes]);
  });

  hostWindow.addEventListener("message", event => {
    if (event.source !== parentWindow || !event.data || typeof event.data !== "object") return;
    const message = event.data;
    if (message.type === "acloud:init" && ready && !initialized && !loadFinished) {
      const fromFigma = typeof message.name === "string" && /\.fig$/i.test(message.name) && bytesOk(message.bytes);
      const useLive = nativeName(message.name) && message.designLive === true;
      if (!fromFigma && !useLive && (!nativeName(message.name) || !nativeBytes(message.bytes))) {
        failLoad();
        return;
      }
      initialized = true;
      if (useLive) {
        liveMode = true;
        mayOverwriteOriginal = false;
        designLive?.enable();
        emit("acloud:design-live:status", { status: "connecting" });
        void (async () => {
          try {
            if (!designLive) throw new Error("Missing Drive live capability");
            const { session } = await hostWindow.figcraft.execute("collab.join", { link: driveLiveInvite });
            await watchLive(session);
          } catch {
            emit("acloud:design-live:status", { status: "failed" });
          }
        })();
        return;
      }
      originalName = message.name;
      importMode = fromFigma;
      canEdit = !fromFigma && message.canEdit === true;
      mayOverwriteOriginal = !fromFigma;
      dispatch("figcraft:open", { name: originalName, bytes: message.bytes });
      if (hostWindow.figcraft) void watchFileOpen().catch(failLoad);
    } else if (message.type === "acloud:request-save" && initialized && (canEdit || importMode || liveMode) && !pending && !pendingCopy) {
      if (liveMode) {
        void downloadLiveCopy();
        return;
      }
      const result = importMode
        ? hostWindow.figcraft?.request("ui.menu.invoke", { id: "file.saveAs" })
        : hostWindow.figcraft?.execute("file.save", {});
      void result?.catch(() => toast("Design could not save this document."));
    } else if (message.type === "acloud:saved" && pending && message.requestId === pending) {
      const id = pending;
      pending = undefined;
      dispatch("figcraft:saved", { id });
    } else if (message.type === "acloud:save-failed" && pending && message.requestId === pending) {
      pending = undefined;
      emit("acloud:dirty", { dirty: true });
    } else if (message.type === "acloud:design-downloaded" && pendingCopy && message.requestId === pendingCopy) {
      const id = pendingCopy;
      pendingCopy = undefined;
      mayOverwriteOriginal = false;
      if (!id.startsWith("live-copy-")) dispatch("figcraft:saved", { id });
      if (!liveMode) toast("Copy downloaded. Further saves from this tab will not overwrite the Drive file.");
    } else if (message.type === "acloud:design-download-failed" && pendingCopy && message.requestId === pendingCopy) {
      pendingCopy = undefined;
    }
  });

  return failLoad;
}
