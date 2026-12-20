export type ThemeTokens = Record<string, string>

export type ProjectSource = { path: string; text: string; canEdit: boolean }
export type EditorProject = { name: string; active: string; files: ProjectSource[] }

function readProject(value: unknown): EditorProject | undefined {
  if (!isRecord(value) || typeof value.name !== 'string' || typeof value.active !== 'string' || !Array.isArray(value.files)) return
  const files: ProjectSource[] = []
  for (const file of value.files) {
    if (!isRecord(file) || typeof file.path !== 'string' || typeof file.text !== 'string' || typeof file.canEdit !== 'boolean') return
    files.push({ path: file.path, text: file.text, canEdit: file.canEdit })
  }
  if (files.some(file => file.path === value.active) && files.some(file => file.path === 'main.tex')) {
    return { name: value.name, active: value.active, files }
  }
}

export type EditorUser = { id: number; name: string }

export type EditorInitPayload = {
  project?: EditorProject
  name: string
  mime: string
  canEdit: boolean
  exportFormat?: 'overleaf' | 'png'
  aiEnabled?: boolean
  serverTex?: boolean
  currentUser?: EditorUser
  text?: string
  bytes?: ArrayBuffer
}

export type HostMessage =
  | { type: 'acloud:theme'; tokens: ThemeTokens }
  | { type: 'acloud:rpc:result'; id: string; ok: boolean; result?: unknown; error?: string }
  | ({ type: 'acloud:init' } & EditorInitPayload)
  | { type: 'acloud:request-save' }
  | { type: 'acloud:save-failed' }
  | { type: 'acloud:saved'; revision: string }

type PendingRpc = {
  resolve: (value: unknown) => void
  reject: (reason: Error) => void
}

const pending = new Map<string, PendingRpc>()
let rpcCounter = 0

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null
}

export function applyThemeTokens(tokens: ThemeTokens): void {
  const root = document.documentElement
  for (const [key, value] of Object.entries(tokens)) {
    if (key.startsWith('--') && typeof value === 'string' && value.trim()) {
      root.style.setProperty(key, value)
      if (key.startsWith('--color-')) {
        const name = key === '--color-subtle' ? 'subtle-foreground' : key.slice(8)
        root.style.setProperty('--' + name, value)
      }
    }
  }
}

export function postReady(): void {
  window.parent.postMessage({ type: 'acloud:ready' }, '*')
}

export function postToast(message: string): void {
  window.parent.postMessage({ type: 'acloud:toast', message }, '*')
}

export function postNavigate(href: string): void {
  window.parent.postMessage({ type: 'acloud:nav', href }, '*')
}

export function postDirty(dirty: boolean): void {
  window.parent.postMessage({ type: 'acloud:dirty', dirty }, '*')
}

export function postSaveText(text: string): void {
  window.parent.postMessage({ type: 'acloud:save', text }, '*')
}

export function postSaveBytes(bytes: Uint8Array): void {
  const copy = bytes.slice().buffer
  window.parent.postMessage({ type: 'acloud:save-bytes', bytes: copy }, '*', [copy])
}

export function rpcCall<T = unknown>(action: string, payload: unknown = {}): Promise<T> {
  const id = `rpc-${++rpcCounter}-${Date.now()}`
  return new Promise<T>((resolve, reject) => {
    pending.set(id, {
      resolve: (value) => resolve(value as T),
      reject,
    })
    window.parent.postMessage({ type: 'acloud:rpc', id, action, payload }, '*')
    window.setTimeout(() => {
      const entry = pending.get(id)
      if (entry) {
        pending.delete(id)
        entry.reject(new Error(`RPC timeout for action "${action}"`))
      }
    }, action === 'tex:compile' ? 105_000 : 30_000)
  })
}

export function subscribeHostMessages(listener: (msg: HostMessage) => void): () => void {
  const onMessage = (event: MessageEvent<unknown>) => {
    if (event.source !== window.parent) return
    const raw = event.data
    if (!isRecord(raw) || typeof raw.type !== 'string') return

    if (raw.type === 'acloud:theme' && isRecord(raw.tokens)) {
      const tokens: ThemeTokens = {}
      for (const [k, v] of Object.entries(raw.tokens)) {
        if (typeof v === 'string') tokens[k] = v
      }
      applyThemeTokens(tokens)
      listener({ type: 'acloud:theme', tokens })
      return
    }

    if (raw.type === 'acloud:rpc:result' && typeof raw.id === 'string') {
      const entry = pending.get(raw.id)
      if (entry) {
        pending.delete(raw.id)
        if (raw.ok === true) {
          const resultObj = isRecord(raw.result) && 'data' in raw.result ? raw.result.data : raw.result
          entry.resolve(resultObj)
        } else {
          entry.reject(new Error(typeof raw.error === 'string' ? raw.error : 'Plugin action failed'))
        }
      }
      return
    }

    if (raw.type === 'acloud:init' && typeof raw.name === 'string') {
      const cu = isRecord(raw.currentUser) && typeof raw.currentUser.id === 'number' && typeof raw.currentUser.name === 'string'
        ? { id: raw.currentUser.id, name: raw.currentUser.name }
        : undefined
      listener({
        type: 'acloud:init',
        name: raw.name,
        project: readProject(raw.project),
        mime: typeof raw.mime === 'string' ? raw.mime : 'application/octet-stream',
        canEdit: raw.canEdit === true,
        exportFormat: raw.exportFormat === 'overleaf' || raw.exportFormat === 'png' ? raw.exportFormat : undefined,
        aiEnabled: raw.aiEnabled === true,
        serverTex: raw.serverTex === true,
        currentUser: cu,
        text: typeof raw.text === 'string' ? raw.text : undefined,
        bytes: raw.bytes instanceof ArrayBuffer ? raw.bytes : undefined,
      })
      return
    }

    if (raw.type === 'acloud:request-save' || raw.type === 'acloud:save-failed') {
      listener({ type: raw.type })
      return
    }

    if (raw.type === 'acloud:saved' && typeof raw.revision === 'string') {
      listener({ type: 'acloud:saved', revision: raw.revision })
    }
  }

  window.addEventListener('message', onMessage)
  return () => window.removeEventListener('message', onMessage)
}

export function postOpenInOverleaf(text: string): void {
  window.parent.postMessage({ type: 'acloud:overleaf', text }, '*')
}

export function postExportPng(bytes: Uint8Array): void {
  const copy = bytes.slice().buffer
  window.parent.postMessage({ type: 'acloud:export-png', bytes: copy }, '*', [copy])
}

export function postExportPdf(bytes: Uint8Array): void {
  const copy = bytes.slice().buffer
  window.parent.postMessage({ type: 'acloud:export-pdf', bytes: copy }, '*', [copy])
}
