import { useEffect, useRef, useState } from 'react'
import { Button } from '@acloud/plugin-sdk'
import { getDocument, GlobalWorkerOptions, type PDFDocumentProxy } from 'pdfjs-dist'
import PdfWorker from 'pdfjs-dist/build/pdf.worker.min.mjs?worker&inline'

function PdfPage({ document, page, zoom }: { document: PDFDocumentProxy; page: number; zoom: number }) {
  const [width, setWidth] = useState(0)
  const canvas = useRef<HTMLCanvasElement>(null)
  const [error, setError] = useState('')
  useEffect(() => {
    const parent = canvas.current?.parentElement
    if (!parent) return
    const resize = new ResizeObserver(entries => setWidth(entries[0].contentRect.width))
    resize.observe(parent)
    return () => resize.disconnect()
  }, [])
  useEffect(() => {
    if (!width) return
    let cancelled = false
    let task: ReturnType<Awaited<ReturnType<PDFDocumentProxy['getPage']>>['render']> | undefined
    void document.getPage(page).then(pdfPage => {
      if (cancelled || !canvas.current) return
      const scale = Math.min(1.7, width / pdfPage.getViewport({ scale: 1 }).width) * zoom / 100
      const viewport = pdfPage.getViewport({ scale })
      const ratio = Math.min(window.devicePixelRatio || 1, 2, 4096 / Math.max(viewport.width, viewport.height))
      const el = canvas.current
      el.width = Math.floor(viewport.width * ratio)
      el.height = Math.floor(viewport.height * ratio)
      el.style.width = viewport.width + 'px'
      el.style.height = viewport.height + 'px'
      task = pdfPage.render({ canvas: el, viewport, transform: [ratio, 0, 0, ratio, 0, 0] })
      return task.promise
    }).catch(error => { if (!cancelled) setError(String(error)) })
    return () => { cancelled = true; task?.cancel() }
  }, [document, page, zoom, width])
  return error ? <p role="alert">{error}</p> : <canvas ref={canvas} aria-label={'PDF page ' + page} />
}

export function PdfPreview({ bytes, zoom }: { bytes: Uint8Array; zoom: number }) {
  const [document, setDocument] = useState<PDFDocumentProxy | null>(null)
  const [error, setError] = useState('')
  const [page, setPage] = useState(1)
  useEffect(() => {
    const port = new PdfWorker()
    GlobalWorkerOptions.workerPort = port
    const loading = getDocument({ data: bytes.slice(), useSystemFonts: true })
    let cancelled = false
    setDocument(null)
    setPage(1)
    setError('')
    void loading.promise.then(doc => { if (!cancelled) setDocument(doc) }).catch(error => { if (!cancelled) setError(String(error)) })
    return () => {
      cancelled = true
      void loading.destroy().finally(() => port.terminate())
    }
  }, [bytes])
  if (error) return <p role="alert">{error}</p>
  if (!document) return <p>Loading PDF…</p>
  return <div className="pdf-preview">
    <PdfPage document={document} page={page} zoom={zoom} />
    <div className="pdf-pages">
      <Button variant="text" compact disabled={page <= 1} onClick={() => setPage(p => p - 1)}>Previous</Button>
      <span>{page} / {document.numPages}</span>
      <Button variant="text" compact disabled={page >= document.numPages} onClick={() => setPage(p => p + 1)}>Next</Button>
    </div>
  </div>
}
