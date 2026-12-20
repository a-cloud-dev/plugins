import { useEffect, useRef, useState } from 'react'
import { getDocument, GlobalWorkerOptions, type PDFDocumentProxy } from 'pdfjs-dist'
import PdfWorker from 'pdfjs-dist/build/pdf.worker.min.mjs?worker&inline'

function PdfPage({
  document,
  page,
  zoom,
}: {
  document: PDFDocumentProxy
  page: number
  zoom: number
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
    if (!width) return
    let cancelled = false
    let task: ReturnType<Awaited<ReturnType<PDFDocumentProxy['getPage']>>['render']> | undefined
    void document.getPage(page).then(pdfPage => {
      if (cancelled || !canvas.current) return
      const available = width
      const scale = available / pdfPage.getViewport({ scale: 1 }).width * zoom / 100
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
  const pages = useRef<HTMLDivElement>(null)
  const report = useRef(onMeta)
  report.current = onMeta

  useEffect(() => {
    const scroller = pages.current?.parentElement
    if (!document || !scroller) return
    let current = 0
    const updatePage = () => {
      const top = scroller.getBoundingClientRect().top + 20
      const children = pages.current?.children
      if (!children?.length) return
      let index = 0
      while (index < children.length - 1 && children[index].getBoundingClientRect().bottom <= top) index++
      if (current === index + 1) return
      current = index + 1
      report.current?.(current, document.numPages)
    }
    const size = new ResizeObserver(updatePage)
    size.observe(scroller)
    if (pages.current) size.observe(pages.current)
    scroller.addEventListener('scroll', updatePage)
    return () => {
      size.disconnect()
      scroller.removeEventListener('scroll', updatePage)
    }
  }, [document])

  useEffect(() => {
    const port = new PdfWorker()
    GlobalWorkerOptions.workerPort = port
    const loading = getDocument({ data: bytes.slice(), useSystemFonts: true })
    let cancelled = false
    setError('')
    void loading.promise.then(doc => {
      if (!cancelled) {
        setDocument(doc)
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
  return <div className="pdf-preview" ref={pages}>
    {Array.from({ length: total }, (_, idx) => {
      const pageNum = idx + 1
      return <PdfPage
        key={pageNum}
        document={document}
        page={pageNum}
        zoom={zoom}
      />
    })}
  </div>
}
