import { bundleFS } from '../../../target/latex/package/dist/platform/browser.js'
import { deflate, inflate } from '../../../target/latex/package/dist/platform/deflate.js'
import { loadFormat } from '../../../target/latex/package/dist/format.js'
import { compileRuns } from '../../../target/latex/package/dist/compile.js'
import { buildBibliography } from './bibtex.js'

let ready

async function init(compressed) {
  const stream = new Blob([compressed]).stream().pipeThrough(new DecompressionStream('gzip'))
  const bytes = new Uint8Array(await new Response(stream).arrayBuffer())
  const n = new DataView(bytes.buffer).getUint32(0, true)
  const entries = JSON.parse(new TextDecoder().decode(bytes.subarray(4, 4 + n)))
  const read = path => {
    const entry = entries[path]
    return entry ? bytes.subarray(4 + n + entry[0], 4 + n + entry[0] + entry[1]) : null
  }
  const index = JSON.parse(
    new TextDecoder().decode(
      new Uint8Array(
        await new Response(new Blob([read('index.json.gz')]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()
      )
    )
  )
  const format = await loadFormat(read('fmt/latex.fmt'))
  return { index, read, format }
}

function buildUserFiles(sources) {
  const encoder = new TextEncoder()
  const files = new Map()
  for (const [path, text] of sources) {
    const encoded = encoder.encode(text)
    files.set(path, encoded)
    if (/\.(?:sty|cls|bst|def)$/i.test(path)) {
      const base = path.split('/').pop()
      if (base && !files.has(base)) files.set(base, encoded)
    }
  }
  return files
}

function makeFS(index, read, files) {
  return {
    ...bundleFS(index, read, files),
    compress: deflate,
    inflate: (b, max) => {
      try { return inflate(b, max) } catch { return new Uint8Array(0) }
    },
  }
}

self.onmessage = async ({ data }) => {
  try {
    if (data.type === 'init') {
      ready = init(data.bundle)
      await ready
      self.postMessage({ type: 'ready' })
    } else if (data.type === 'compile') {
      const { index, read, format } = await ready
      const files = buildUserFiles(data.sources)
      const mainFile = typeof data.mainFile === 'string' && data.mainFile ? data.mainFile : 'main.tex'
      const jobname = mainFile.replace(/\.[^/.]+$/, '').split('/').pop() || 'main'
      const limits = { expand_depth: 2000, main_memory: 2000000 }

      let { engine, runs } = await compileRuns({
        fs: makeFS(index, read, files),
        format,
        file: mainFile,
        jobname,
        runs: 'auto',
        limits,
      })

      const auxText = engine.outputFiles?.get(`${jobname}.aux`)
      const bbl = buildBibliography(auxText, data.sources)
      if (bbl) {
        files.set(`${jobname}.bbl`, new TextEncoder().encode(bbl))
        const second = await compileRuns({
          fs: makeFS(index, read, files),
          format,
          file: mainFile,
          jobname,
          runs: 'auto',
          limits,
        })
        engine = second.engine
        runs += second.runs
      }

      self.postMessage({ type: 'result', id: data.id, pdf: engine.pdf, log: engine.log, ok: engine.history <= 1, runs })
    }
  } catch (error) {
    self.postMessage({ type: 'error', id: data.id, message: String(error) })
  }
}
