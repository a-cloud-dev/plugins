import { bundleFS, indexLookup } from '../../../target/latex/package/dist/platform/browser.js'
import { deflate, inflate } from '../../../target/latex/package/dist/platform/deflate.js'
import { loadFormat } from '../../../target/latex/package/dist/format.js'
import { compileRuns } from '../../../target/latex/package/dist/compile.js'
let ready
async function init(compressed) {
  const stream = new Blob([compressed]).stream().pipeThrough(new DecompressionStream('gzip'))
  const bytes = new Uint8Array(await new Response(stream).arrayBuffer())
  const n = new DataView(bytes.buffer).getUint32(0, true)
  const entries = JSON.parse(new TextDecoder().decode(bytes.subarray(4, 4+n)))
  const read = path => {
    const entry = entries[path]
    return entry ? bytes.subarray(4+n+entry[0], 4+n+entry[0]+entry[1]) : null
  }
  const index = JSON.parse(new TextDecoder().decode(new Uint8Array(await new Response(new Blob([read('index.json.gz')]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer())))
  const format = await loadFormat(read('fmt/latex.fmt'))
  return { index, read, format }
}
self.onmessage = async ({ data }) => {
  try {
    if (data.type === 'init') {
      ready = init(data.bundle)
      await ready
      self.postMessage({ type: 'ready' })
    } else if (data.type === 'compile') {
      const { index, read, format } = await ready
      const files = new Map([['main.tex', new TextEncoder().encode(data.source)]])
      const fs = { ...bundleFS(index, read, files), compress: deflate, inflate: (b, max) => { try { return inflate(b, max) } catch { return new Uint8Array(0) } } }
      const { engine, runs } = await compileRuns({ fs, format, file: 'main.tex', runs: 'auto', limits: { expand_depth: 2000, main_memory: 2000000 } })
      self.postMessage({ type: 'result', pdf: engine.pdf, log: engine.log, ok: engine.history <= 1, runs })
    }
  } catch (error) {
    self.postMessage({ type: 'error', message: String(error) })
  }
}
