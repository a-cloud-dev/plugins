import type { PDFDocumentProxy } from 'pdfjs-dist'
import type { Page } from './pages.ts'

export type Link = { x: number; y: number; width: number; height: number; to: unknown; address: string | null }
export type Target = { page: number; y: number }

const isNumber = (value: unknown): value is number => typeof value === 'number'
const isPlace = (value: unknown): value is { num: number; gen: number } => typeof value === 'object' && value !== null && 'num' in value && 'gen' in value && isNumber(value.num) && isNumber(value.gen)

export async function linksOf({ proxy }: Page): Promise<Link[]> {
  const viewport = proxy.getViewport({ scale: 1 })
  const found: Record<string, unknown>[] = await proxy.getAnnotations()
  return found.flatMap(({ subtype, rect, dest, url }) => {
    if (subtype !== 'Link' || !Array.isArray(rect) || (!dest && typeof url !== 'string')) return []
    const [left, bottom, right, top] = rect.map(Number)
    const [a = 0, b = 0] = viewport.convertToViewportPoint(left ?? 0, bottom ?? 0).map(Number)
    const [c = 0, d = 0] = viewport.convertToViewportPoint(right ?? 0, top ?? 0).map(Number)
    return [{ x: Math.min(a, c), y: Math.min(b, d), width: Math.abs(c - a), height: Math.abs(d - b), to: dest ?? null, address: typeof url === 'string' ? url : null }]
  })
}

export async function targetOf(document: PDFDocumentProxy, pages: readonly Page[], to: unknown): Promise<Target | null> {
  const place: unknown = typeof to === 'string' ? await document.getDestination(to) : to
  if (!Array.isArray(place)) return null
  const [where, kind, left, top] = place
  const at = isPlace(where) ? await document.getPageIndex(where) : isNumber(where) ? where : -1
  const page = pages[at]
  if (!page) return null
  const name: unknown = typeof kind === 'object' && kind !== null && 'name' in kind ? kind.name : ''
  const height = name === 'XYZ' ? top : name === 'FitH' || name === 'FitBH' ? left : null
  if (!isNumber(height)) return { page: at + 1, y: 0 }
  const [, y] = page.proxy.getViewport({ scale: 1 }).convertToViewportPoint(0, height)
  return { page: at + 1, y: Number(y) }
}
