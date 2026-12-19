import { useEffect, useRef, useState } from 'react'
import { getDocument, GlobalWorkerOptions, type PDFDocumentProxy } from 'pdfjs-dist'
import PdfWorker from 'pdfjs-dist/build/pdf.worker.min.mjs?worker&inline'

function PdfPage({
  document,
  page,
  zoom,
  onVisible,
}: {
  document: PDFDocumentProxy
  page: number
  zoom: number
  onVisible?: (page: number) => void
}) {
  const [width, setWidth] = useState(0)
  const host = useRef<HTMLDivElement>(null)
  const canvas = useRef<HTMLCanvasElement>(null)
  const [error, setError] = useState('')

  useEffect(() => {
    const parent = host.current?.parentElement
    if (!parent) return
    const resize = new ResizeObserver(entries => setWidth(entries[0].contentRect.width))
    resize.observe(parent)
    return () => resize.disconnect()
  }, [])

  useEffect(() => {
    const node = host.current
    if (!node || !onVisible) return
    const observer = new IntersectionObserver(
      entries => {
        if (entries.some(entry => entry.isIntersecting && entry.intersectionRatio >= 0.45)) {
          onVisible(page)
        }
      },
      { threshold: [0.45] },
    )
    observer.observe(node)
    return () => observer.disconnect()
  }, [page, onVisible])

  useEffect(() => {
    if (!width) return
    let cancelled = false
    let task: ReturnType<Awaited<ReturnType<PDFDocumentProxy['getPage']>>['render']> | undefined
    void document.getPage(page).then(pdfPage => {
      if (cancelled || !canvas.current) return
      const available = Math.max(240, width - 36)
      const scale = Math.min(1.85, available / pdfPage.getViewport({ scale: 1 }).width) * zoom / 100
      const viewport = pdfPage.getViewport({ scale })
      const ratio = Math.min(window.devicePixelRatio || 1, 2, 4096 / Math.max(viewport.width, viewport.height))
      const el = canvas.current
      el.width = Math.floor(viewport.width * ratio)
      el.height = Math.floor(viewport.height * ratio)
      el.style.width = viewport.width + 'px'
      el.style.height = viewport.height + 'px'
      task = pdfPage.render({ canvas: el, viewport, transform: [ratio, 0, 0, ratio, 0, 0] })
      return task.promise
    }).catch(err => {
      if (!cancelled && String(err).indexOf('RenderingCancelledException') === -1) {
        setError(String(err))
      }
    })
    return () => {
      cancelled = true
      task?.cancel()
    }
  }, [document, page, zoom, width])

  return <div className="pdf-page-frame" ref={host} data-pdf-page={page}>
    {error ? <p role="alert">{error}</p> : <canvas ref={canvas} aria-label={'PDF page ' + page} />}
  </div>
}

export function PdfPreview({
  bytes,
  zoom,
  onMeta,
}: {
  bytes: Uint8Array
  zoom: number
  onMeta?: (currentPage: number, totalPages: number) => void
}) {
  const [document, setDocument] = useState<PDFDocumentProxy | null>(null)
  const [error, setError] = useState('')
  const [currentPage, setCurrentPage] = useState(1)

  useEffect(() => {
    const port = new PdfWorker()
    GlobalWorkerOptions.workerPort = port
    const loading = getDocument({ data: bytes.slice(), useSystemFonts: true })
    let cancelled = false
    setError('')
    void loading.promise.then(doc => {
      if (!cancelled) {
        setDocument(doc)
        setCurrentPage(1)
        onMeta?.(1, doc.numPages)
      }
    }).catch(err => {
      if (!cancelled) setError(String(err))
    })
    return () => {
      cancelled = true
      void loading.destroy().finally(() => port.terminate())
    }
  }, [bytes])

  if (error) return <p role="alert" className="pdf-error">{error}</p>
  if (!document) return <p className="pdf-loading">Rendering PDF…</p>

  const total = document.numPages
  return <div className="pdf-preview">
    {Array.from({ length: total }, (_, idx) => {
      const pageNum = idx + 1
      return <PdfPage
        key={pageNum}
        document={document}
        page={pageNum}
        zoom={zoom}
        onVisible={p => {
          if (p !== currentPage) {
            setCurrentPage(p)
            onMeta?.(p, total)
          }
        }}
      />
    })}
  </div>
}
