import { workerBase64, bundleBase64 } from '../../../../target/latex/embedded'

function decode(value: string) {
  const text = atob(value)
  const bytes = new Uint8Array(text.length)
  for (let i = 0; i < text.length; i++) bytes[i] = text.charCodeAt(i)
  return bytes
}

export function compileTex(source: string) {
  const url = URL.createObjectURL(new Blob([decode(workerBase64)], { type: 'text/javascript' }))
  const worker = new Worker(url)
  URL.revokeObjectURL(url)
  let timer: ReturnType<typeof setTimeout>
  let cancel: () => void = () => undefined
  const result = new Promise<{ pdf: Uint8Array | null; log: string; ok: boolean }>((resolve, reject) => {
    const finish = () => { clearTimeout(timer); worker.terminate() }
    cancel = () => { finish(); reject(new Error('Compilation cancelled')) }
    timer = setTimeout(() => { finish(); reject(new Error('Compilation exceeded 20 seconds')) }, 20000)
    worker.onerror = event => { finish(); reject(new Error(event.message || 'Compiler worker failed')) }
    worker.onmessage = event => {
      if (event.data.type === 'ready') worker.postMessage({ type: 'compile', source })
      else if (event.data.type === 'result') { finish(); resolve(event.data) }
      else if (event.data.type === 'error') { finish(); reject(new Error(event.data.message)) }
    }
    const bundle = decode(bundleBase64)
    worker.postMessage({ type: 'init', bundle }, [bundle.buffer])
  })
  return { result, cancel: () => cancel() }
}
