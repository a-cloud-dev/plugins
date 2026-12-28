const KEPT = JSON.stringify({ switches: {}, added: [{ from: 'mfg', to: 'Mit freundlichen Grüßen' }], removed: [] })
import { dialog } from './cloud.js'

const { file, kind, folder, name, at } = window.opened
const listeners = []
window.uploads = []
window.given = []
window.heard = {}
window.tell = (type, data) => listeners.forEach((listener) => listener({ type, data }))

const me = Math.random().toString(36).slice(2)
const ask = async (act, data = null) => (await fetch(`/room/${act}/${file}?me=${me}`, { method: 'POST', body: JSON.stringify(data) })).json()

async function join(_kind, _id, handlers) {
  window.update = () => handlers.onClosed('updated')
  const line = new EventSource(`/room/listen/${file}?me=${me}&name=${name}`)
  line.onmessage = ({ data }) => {
    const message = JSON.parse(data)
    if (message.t === 'joined') handlers.onSnapshot({ version: message.version, write: message.write, snapshot: null })
    if (message.ops?.length) handlers.onOps(message.ops)
    if (message.t === 'presence') handlers.onPresence(message.members)
    if (message.t === 'signal') handlers.onSignal(message.from, message.data)
  }
  return {
    send: (ops, { after, batch }) => ask('send', { ops, after, batch }),
    presence: (state) => ask('presence', state),
    signal: (data) => ask('signal', data),
    snapshot: async () => {},
    leave: async () => line.close(),
  }
}

const shared = {
  save: ({ upload, version }) => ask('save', { version, bytes: window.uploads[upload - 1] }).then((kept) => window.tell('saved', kept)),
  now: () => ask('now').then((version) => window.tell('now', version)),
  fresh: () => ask('now').then((version) => window.tell('fresh', version)),
}
const alone = { save: () => setTimeout(() => window.tell('saved', { outcome: 'saved', version: null })) }

const surface = {
  data: { file: '1', name: file, kind, version: '1', size: 1, writable: name !== 'Leserin', person: name ?? 'Ada Muster', options: KEPT, words: '{"words":["Blorix"]}', at: at },
  theme: { dark: false, locale: 'de', tokens: {} },
  files: ['content'],
  assets: `${location.protocol}//${location.host}/assets/`,
  onData: () => () => {},
  onTheme: () => () => {},
  onFiles: () => () => {},
  onFocus: () => () => {},
  onStay: (listener) => ((window.stay = listener), () => {}),
  onMessage: (listener) => (listeners.push(listener), () => {}),
  send: (type, data) => {
    window.heard[type] = data ?? true
    ;(name ? shared : alone)[type]?.(data)
  },
  read: async () => (await fetch(name ? `/room/content/${file}` : `${folder}${file}`)).arrayBuffer(),
  upload: async (_name, blob) => window.cut ? Promise.reject(new Error('cut')) : String(window.uploads.push([...new Uint8Array(await blob.arrayBuffer())])),
  open: async () => {},
  dialog,
  menu: async (asked) => ((window.heard.menu = asked), null),
  download: async (given, blob) => void window.given.push({ name: given, bytes: [...new Uint8Array(await blob.arrayBuffer())] }),
  print: () => {},
  live: { join: (...asked) => (name ? join(...asked) : Promise.reject(new Error('nobody else is here'))) },
}
if (name) surface.data.version = await ask('now')
const { default: draw } = await import(`${surface.assets}${kind}.js`)
draw(surface)
