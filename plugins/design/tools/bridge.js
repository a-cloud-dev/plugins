function connectDrive(canvas, hostWindow = window) {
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

  canvas.addEventListener("figcraft:ready", () => {
    if (!ready) {
      ready = true;
      emit("acloud:ready");
    }
  });
  canvas.addEventListener("figcraft:dirty", event => {
    if (initialized && (canEdit || importMode) && typeof event.detail?.dirty === "boolean") {
      emit("acloud:dirty", { dirty: event.detail.dirty });
    }
  });
  canvas.addEventListener("figcraft:failed", event => {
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
    if (message.type === "acloud:init" && ready && !initialized) {
      const fromFigma = typeof message.name === "string" && /\.fig$/i.test(message.name) && bytesOk(message.bytes);
      if (!fromFigma && (!nativeName(message.name) || !nativeBytes(message.bytes))) {
        toast("Design could not open this file.");
        return;
      }
      initialized = true;
      originalName = message.name;
      importMode = fromFigma;
      canEdit = !fromFigma && message.canEdit === true;
      mayOverwriteOriginal = !fromFigma;
      dispatch("figcraft:open", { name: originalName, bytes: message.bytes });
    } else if (message.type === "acloud:request-save" && initialized && (canEdit || importMode) && !pending && !pendingCopy) {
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
      dispatch("figcraft:saved", { id });
      toast("Copy downloaded. Further saves from this tab will not overwrite the Drive file.");
    } else if (message.type === "acloud:design-download-failed" && pendingCopy && message.requestId === pendingCopy) {
      pendingCopy = undefined;
    }
  });
}
