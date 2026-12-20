import { workerBase64, bundleBase64 } from '../../../../target/latex/embedded'

export type CompileOutcome = {
  pdf: Uint8Array | null
  log: string
  ok: boolean
  runs?: number
  durationMs: number
}

function decode(value: string) {
  const text = atob(value)
  const bytes = new Uint8Array(text.length)
  for (let i = 0; i < text.length; i++) bytes[i] = text.charCodeAt(i)
  return bytes
}

let worker: Worker | null = null
let workerReady: Promise<Worker> | null = null
let jobCounter = 0

function resetWorker() {
  if (worker) {
    worker.terminate()
    worker = null
  }
  workerReady = null
}

function ensureWorker(): Promise<Worker> {
  if (workerReady) return workerReady
  const url = URL.createObjectURL(new Blob([decode(workerBase64)], { type: 'text/javascript' }))
  const instance = new Worker(url)
  URL.revokeObjectURL(url)
  worker = instance
  workerReady = new Promise<Worker>((resolve, reject) => {
    const onMessage = (event: MessageEvent) => {
      if (event.data?.type === 'ready') {
        instance.removeEventListener('message', onMessage)
        instance.removeEventListener('error', onError)
        resolve(instance)
      } else if (event.data?.type === 'error' && !event.data?.id) {
        instance.removeEventListener('message', onMessage)
        instance.removeEventListener('error', onError)
        resetWorker()
        reject(new Error(event.data.message || 'Compiler initialization failed'))
      }
    }
    const onError = (event: ErrorEvent) => {
      instance.removeEventListener('message', onMessage)
      instance.removeEventListener('error', onError)
      resetWorker()
      reject(new Error(event.message || 'Compiler worker failed'))
    }
    instance.addEventListener('message', onMessage)
    instance.addEventListener('error', onError)
    const bundle = decode(bundleBase64)
    instance.postMessage({ type: 'init', bundle }, [bundle.buffer])
  })
  return workerReady
}

export function disposeCompiler() {
  resetWorker()
}

export function compileTex(sources: [string, string][], mainFile = 'main.tex') {
  const id = ++jobCounter
  const startedAt = performance.now()
  let timer: ReturnType<typeof setTimeout> | undefined
  let settled = false
  let abort: () => void = () => undefined

  const result = new Promise<CompileOutcome>((resolve, reject) => {
    let active: Worker | null = null
    let onMessage: ((event: MessageEvent) => void) | null = null
    let onError: ((event: ErrorEvent) => void) | null = null

    const cleanup = () => {
      if (timer) clearTimeout(timer)
      if (active && onMessage) active.removeEventListener('message', onMessage)
      if (active && onError) active.removeEventListener('error', onError)
    }

    abort = () => {
      if (settled) return
      settled = true
      cleanup()
      resetWorker()
      reject(new Error('Compilation cancelled'))
    }

    timer = setTimeout(() => {
      if (settled) return
      settled = true
      cleanup()
      resetWorker()
      reject(new Error('Compilation exceeded 20 seconds'))
    }, 20000)

    void ensureWorker().then(
      instance => {
        if (settled) return
        active = instance
        onMessage = event => {
          if (event.data?.id !== id) return
          settled = true
          cleanup()
          if (event.data.type === 'result') {
            resolve({
              pdf: event.data.pdf,
              log: event.data.log,
              ok: event.data.ok,
              runs: event.data.runs,
              durationMs: Math.round(performance.now() - startedAt),
            })
          } else {
            reject(new Error(event.data.message || 'Compilation failed'))
          }
        }
        onError = event => {
          if (settled) return
          settled = true
          cleanup()
          resetWorker()
          reject(new Error(event.message || 'Compiler worker failed'))
        }
        instance.addEventListener('message', onMessage)
        instance.addEventListener('error', onError)
        instance.postMessage({ type: 'compile', id, sources, mainFile })
      },
      error => {
        if (settled) return
        settled = true
        cleanup()
        reject(error instanceof Error ? error : new Error(String(error)))
      },
    )
  })

  return { result, cancel: () => abort() }
}
