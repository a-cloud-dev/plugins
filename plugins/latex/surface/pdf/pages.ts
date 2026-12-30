import { getDocument, GlobalWorkerOptions, type PDFDocumentProxy, type PDFPageProxy } from 'pdfjs-dist'

export type Page = { proxy: PDFPageProxy; width: number; height: number }
export type Opened = { document: PDFDocumentProxy | null; pages: Page[] }

let ready: Promise<void> | null = null

function started(assets: string): Promise<void> {
  ready ??= fetch(new URL('pdf.js', assets))
    .then((answer) => answer.text())
    .then((code) => {
      const address = URL.createObjectURL(new Blob([code], { type: 'text/javascript' }))
      GlobalWorkerOptions.workerPort = new Worker(address)
    })
  ready.catch(() => (ready = null))
  return ready
}

export function warm(assets: string): void {
  void started(assets).catch(() => undefined)
}

export async function opened(bytes: Uint8Array<ArrayBuffer>, assets: string): Promise<Opened> {
  await started(assets)
  const document = await getDocument({ data: bytes.slice(), enableXfa: false }).promise
  const numbers = Array.from({ length: document.numPages }, (_, at) => at + 1)
  const pages = await Promise.all(numbers.map(async (number) => {
    const proxy = await document.getPage(number)
    const { width, height } = proxy.getViewport({ scale: 1 })
    return { proxy, width, height }
  }))
  return { document, pages }
}
