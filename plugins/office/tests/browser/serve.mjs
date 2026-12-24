import { readdir, readFile } from 'node:fs/promises'
import { createServer } from 'node:http'
import { fileURLToPath } from 'node:url'

const ROOT = fileURLToPath(new URL('../../', import.meta.url))
const TYPES = { js: 'text/javascript', css: 'text/css', wasm: 'application/wasm', html: 'text/html' }
const KINDS = { docx: 'document', xlsx: 'sheet', csv: 'sheet', pptx: 'slides' }
const folderOf = (file) => (file.endsWith('.csv') ? '/tests/browser/files/' : '/templates/')
const TOKENS = ':root{--background:#fff;--foreground:#1f1f1e;--sidebar:#fbfbfa;--muted:#f4f4f2;--muted-foreground:#6f6e69;--border:#e9e9e7;--primary:#5e6ad2;--primary-foreground:#fff;--ring:#5e6ad2}'

export const FRAME = 'allow-scripts allow-modals allow-forms'

const outside = (query) => `<!doctype html><style>body{margin:0}iframe{border:0;width:100vw;height:100vh;display:block}</style><iframe sandbox="${FRAME}" src="/inside?${query}"></iframe>`

const KEPT = JSON.stringify({ switches: {}, added: [{ from: 'mfg', to: 'Mit freundlichen Grüßen' }], removed: [] })

const inside = (file) => `<!doctype html><html lang="de"><meta charset="utf-8"><style>${TOKENS}</style><body><script type="module">
const listeners = []
window.uploads = []
window.given = []
window.heard = {}
window.tell = (type, data) => listeners.forEach((listener) => listener({ type, data }))
const surface = {
  data: { file: '1', name: ${JSON.stringify(file)}, kind: ${JSON.stringify(KINDS[file.split('.').pop()])}, size: 1, writable: true, person: 'Ada Muster', options: ${JSON.stringify(KEPT)} },
  theme: { dark: false, locale: 'de', tokens: {} },
  files: ['content'],
  assets: location.protocol + '//' + location.host + '/assets/',
  onData: () => () => {}, onTheme: () => () => {}, onFiles: () => () => {}, onFocus: () => () => {},
  onMessage: (listener) => (listeners.push(listener), () => {}),
  send: (type, data) => (heard[type] = data ?? true, type === 'save') && setTimeout(() => tell('saved', 'saved')),
  read: async () => (await fetch('${folderOf(file)}${file}')).arrayBuffer(),
  upload: async (name, blob) => String(uploads.push([...new Uint8Array(await blob.arrayBuffer())])),
  open: async () => {}, download: async (name, blob) => void given.push({ name, bytes: [...new Uint8Array(await blob.arrayBuffer())] }), print: () => {},
}
;(await import(surface.assets + 'editor.js')).default(surface)
</script>`

let built = new Map()

const sizes = (files) => [...files].map(([name, bytes]) => `${name}:${bytes.length}`).join()

async function readBuilt() {
  const folder = `${ROOT}target/acloud/assets/`
  const found = new Map()
  for (const name of (await readdir(folder)).sort()) found.set(`/assets/${name}`, await readFile(folder + name))
  return found
}

async function keepBuilt() {
  const until = Date.now() + 30_000
  let last = ''
  while (Date.now() < until) {
    built = await readBuilt().catch(() => new Map())
    const now = sizes(built)
    if (built.has('/assets/editor.js') && now === last) return
    last = now
    await new Promise((ready) => setTimeout(ready, 700))
  }
  throw new Error('the plugin is not built: run acloud-plugin build')
}

async function answer({ pathname, searchParams }) {
  if (pathname === '/') return ['html', outside(searchParams)]
  if (pathname === '/inside') return ['html', inside(searchParams.get('file'))]
  const place = pathname.startsWith('/assets/') ? 'surface' : '.'
  const found = built.get(pathname) ?? (await readFile(`${ROOT}${place}${pathname}`).catch(() => null))
  return found && [pathname.split('.').pop(), found]
}

export async function serve() {
  await keepBuilt()
  const server = createServer(async (request, response) => {
    const found = await answer(new URL(request.url, 'http://here'))
    response.setHeader('access-control-allow-origin', '*')
    if (!found) return response.writeHead(404).end()
    response.setHeader('content-type', TYPES[found[0]] ?? 'application/octet-stream')
    response.end(found[1])
  })
  return new Promise((ready) => server.listen(0, '127.0.0.1', () => ready({ address: `http://127.0.0.1:${server.address().port}`, stop: () => server.close() })))
}
