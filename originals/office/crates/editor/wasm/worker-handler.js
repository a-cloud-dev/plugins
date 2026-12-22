export function createHandler(glue) {
  let wasm = null
  let fonts = []
  let session = null
  let source = null
  let log = []
  let mode = 'coalesce'
  let author = null
  let authorName = null
  let dead = false

  async function boot() {
    await glue.default({ module_or_path: wasm })
    for (const font of fonts) glue.addFont(font)
  }

  function reopen() {
    session = glue.Session.open(source.kind, source.name, source.bytes)
    session.setHistoryMode(mode)
    if (author !== null) session.setAuthor(author)
    if (authorName !== null) session.setAuthorName(authorName)
  }

  function record(command, params, outcomeText) {
    if (JSON.parse(outcomeText).changed) log.push({ command, params })
    return outcomeText
  }

  const methods = {
    async init({ module, fontFiles }) {
      wasm = module
      fonts = fontFiles ?? []
      await boot()
      return null
    },
    open({ kind, name, bytes }) {
      source = { kind, name, bytes }
      log = []
      reopen()
      return null
    },
    run({ command, params, origin }) {
      const text = origin === 'remote' ? session.runRemote(command, JSON.stringify(params)) : session.run(command, JSON.stringify(params))
      return JSON.parse(record(command, params, text))
    },
    setAutocorrect({ on }) {
      session.setAutocorrect(on)
      return null
    },
    setAuthor(value) {
      author = value.author
      session.setAuthor(author)
      return null
    },
    setAuthorName(value) {
      authorName = value.name
      session.setAuthorName(authorName)
      return null
    },
    anchoredParams: ({ params }) => JSON.parse(session.anchoredParams(JSON.stringify(params ?? {}))),
    applyCommitted({ op }) {
      const text = session.applyCommitted(JSON.stringify(op))
      if (JSON.parse(text).changed) log.push({ command: op.command, params: op.params, committed: op })
      return JSON.parse(text)
    },
    applyPending({ op }) {
      const result = JSON.parse(session.applyPending(JSON.stringify(op)))
      if (result.changed) log.push({ pending: op })
      return result
    },
    rewindPending() {
      const result = JSON.parse(session.rewindPending())
      log = log.filter((step) => !step.pending)
      return result
    },
    undo: () => JSON.parse(session.undo()),
    redo: () => JSON.parse(session.redo()),
    commands: () => JSON.parse(session.commands()),
    view: ({ query }) => JSON.parse(session.view(JSON.stringify(query ?? {}))),
    state: () => JSON.parse(session.state()),
    setHistoryMode({ mode: next }) {
      mode = next
      session.setHistoryMode(next)
      return null
    },
    tile({ query }) {
      const tile = session.tile(JSON.stringify(query))
      return { width: tile.width, height: tile.height, rgba: tile.rgba }
    },
    save: ({ format }) => session.save(format),
    async recover() {
      await boot()
      reopen()
      const replay = log
      log = []
      for (const step of replay) {
        if (step.pending) methods.applyPending({ op: step.pending })
        else if (step.committed) methods.applyCommitted({ op: step.committed })
        else methods.run({ command: step.command, params: step.params, origin: 'local' })
      }
      dead = false
      return { replayed: replay.length }
    },
  }

  const transferables = (result) => {
    if (result instanceof Uint8Array) return [result.buffer]
    if (result && result.rgba instanceof Uint8Array) return [result.rgba.buffer]
    return []
  }

  return async function handle(request) {
    const { id, method, args } = request
    if (dead && method !== 'recover' && method !== 'init') return { response: { id, ok: false, error: 'the engine stopped after an internal error; send recover', trapped: true }, transfer: [] }
    try {
      const run = methods[method]
      if (!run) return { response: { id, ok: false, error: `unknown method ${method}`, trapped: false }, transfer: [] }
      const result = await run(args ?? {})
      return { response: { id, ok: true, result }, transfer: transferables(result) }
    } catch (cause) {
      const trapped = cause instanceof WebAssembly.RuntimeError
      dead ||= trapped
      return { response: { id, ok: false, error: String(cause?.message ?? cause), trapped }, transfer: [] }
    }
  }
}
