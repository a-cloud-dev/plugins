import { readdir, readFile } from 'node:fs/promises'
import { createServer } from 'node:http'
import { fileURLToPath } from 'node:url'
import { room } from './room.mjs'

const ROOT = fileURLToPath(new URL('../../', import.meta.url))
const TYPES = { js: 'text/javascript', css: 'text/css', wasm: 'application/wasm', html: 'text/html' }
const KINDS = { docx: 'document', xlsx: 'sheet', csv: 'sheet', pptx: 'slides' }
const OURS = ['kunden.csv', 'locked.docx', 'locked.xlsx', 'locked.pptx']
const folderOf = (file) => (OURS.includes(file) ? '/tests/browser/files/' : '/templates/')
const COLOURS = '--background:#fff;--foreground:#1f1f1e;--sidebar:#fbfbfa;--muted:#f4f4f2;--muted-foreground:#6f6e69;--border:#e9e9e7;--primary:#5e6ad2;--primary-hover:#525dc4;--primary-foreground:#fff;--ring:#5e6ad2;--input:#dcdcd8;--accent:#efefed;--popover:#fff;--popover-foreground:#1f1f1e;--subtle:#8b8a85'
const MEASURES = '--spacing:.25rem;--spacing-control:2rem;--spacing-dense:1.75rem;--spacing-row:2.25rem;--radius-sm:4px;--radius-md:6px;--radius-lg:8px;--text-xs:.75rem;--text-xs--line-height:1rem;--text-sm:.8125rem;--text-sm--line-height:1.125rem;--text-base:.875rem;--text-base--line-height:1.25rem'
const TOKENS = `:root{${COLOURS};${MEASURES}}`

export const FRAME = 'allow-scripts allow-modals allow-forms'

const outside = (query) => `<!doctype html><style>body{margin:0}iframe{border:0;width:100vw;height:100vh;display:block}</style><iframe sandbox="${FRAME}" src="/inside?${query}"></iframe>`

const inside = (query) => {
  const file = query.get('file')
  const opened = { file, name: query.get('name'), at: query.get('at') ?? '', kind: KINDS[file.split('.').pop()], folder: folderOf(file) }
  return `<!doctype html><html lang="de"><meta charset="utf-8"><style>${TOKENS}</style><body><script>window.opened = ${JSON.stringify(opened)}</script><script type="module" src="/tests/browser/inside.js"></script>`
}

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
    if (built.has('/assets/document.js') && now === last) return
    last = now
    await new Promise((ready) => setTimeout(ready, 700))
  }
  throw new Error('the plugin is not built: run acloud-plugin build')
}

async function answer({ pathname, searchParams }) {
  if (pathname === '/') return ['html', outside(searchParams)]
  if (pathname === '/inside') return ['html', inside(searchParams)]
  const place = pathname.startsWith('/assets/') ? 'surface' : '.'
  const found = built.get(pathname) ?? (await readFile(`${ROOT}${place}${pathname}`).catch(() => null))
  return found && [pathname.split('.').pop(), found]
}

export async function serve() {
  await keepBuilt()
  const shared = room((file) => readFile(`${ROOT}.${folderOf(file)}${file}`))
  const server = createServer(async (request, response) => {
    const address = new URL(request.url, 'http://here')
    response.setHeader('access-control-allow-origin', '*')
    if (address.pathname.startsWith('/room/')) return shared(request, response, address)
    const found = await answer(address)
    if (!found) return response.writeHead(404).end()
    response.setHeader('content-type', TYPES[found[0]] ?? 'application/octet-stream')
    response.end(found[1])
  })
  return new Promise((ready) => server.listen(0, '127.0.0.1', () => ready({ address: `http://127.0.0.1:${server.address().port}`, stop: () => server.close() })))
}
