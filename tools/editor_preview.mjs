import { createServer } from 'vite'
import { resolve, basename } from 'node:path'
import { realpathSync, existsSync } from 'node:fs'

const plugin = process.argv[2]
if (!plugin || !/^[a-z0-9-]+$/.test(plugin)) {
  process.stderr.write('Usage: node tools/editor_preview.mjs <plugin>\n')
  process.exit(1)
}

const root = resolve('plugins', plugin, 'web')
const allowed = [resolve('.'), ...['.core-ui', 'target/latex', 'node_modules'].filter(existsSync).map(path => realpathSync(path))]
const preview = {
  name: 'editor-preview',
  configureServer(server) {
    server.middlewares.use((request, response, next) => {
      if (request.url?.split('?')[0] !== '/preview') return next()
      response.setHeader('Content-Type', 'text/html')
      response.end(`<!doctype html><html><head><meta charset="utf-8"><title>Editor preview</title></head>
<body><header><button id="save">Request save</button> <label><input id="editable" type="checkbox" checked> Editable</label> <output id="status">Loading</output></header>
<iframe title="Editor" style="width:100%;height:85vh;border:0"></iframe>
<script type="module">
const frame = document.querySelector('iframe')
const status = document.querySelector('output')
const editable = document.querySelector('#editable')
let text = 'Preview document'
let bytes
let revision = 0
const send = (message) => frame.contentWindow.postMessage(message, location.origin)
const init = () => send({ type: 'acloud:init', protocol: { version: 1, capabilities: ['save','dirty','rpc','theme','navigate','export'] }, name: 'preview.txt', mime: 'text/plain', canEdit: editable.checked, text, bytes })
window.addEventListener('message', (event) => {
  if (event.source !== frame.contentWindow || event.origin !== location.origin) return
  const msg = event.data
  if (!msg || typeof msg.type !== 'string') return
  if (msg.type === 'acloud:ready') {
    send({ type: 'acloud:theme', tokens: { '--color-primary': '#2563eb' } })
    init()
    status.value = 'Ready'
  } else if (msg.type === 'acloud:dirty') status.value = msg.dirty ? 'Unsaved changes' : 'Saved'
  else if (msg.type === 'acloud:save' || msg.type === 'acloud:save-bytes') {
    if (!editable.checked) return send({ type: 'acloud:save-failed' })
    if (msg.type === 'acloud:save') { text = msg.text; bytes = undefined }
    else { bytes = msg.bytes; text = undefined }
    send({ type: 'acloud:saved', revision: String(++revision) })
    status.value = 'Saved in preview'
  } else if (msg.type === 'acloud:rpc') {
    send({ type: 'acloud:rpc:result', id: msg.id, ok: false, error: 'RPC is unavailable in preview' })
  } else if (msg.type === 'acloud:toast') status.value = msg.message
})
document.querySelector('#save').onclick = () => send({ type: 'acloud:request-save' })
editable.onchange = init
frame.src = '/editor.html'
</script></body></html>`)
    })
  },
}

const server = await createServer({ root, configFile: resolve(root, 'vite.config.ts'), plugins: [preview], resolve: { dedupe: ['react', 'react-dom'] }, server: { host: '127.0.0.1', fs: { allow: allowed } } })
await server.listen()
server.printUrls()
process.stdout.write(`Preview for ${basename(root)}: http://127.0.0.1:${server.config.server.port}/preview\n`)
