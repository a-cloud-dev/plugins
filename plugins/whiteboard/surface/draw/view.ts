import type { Point, Rect } from '../model/geometry.ts'

export type View = { readonly x: number; readonly y: number; readonly zoom: number }

export const LEAST = 0.02
export const MOST = 8

export const toBoard = ({ x, y }: Point, view: View): Point => ({ x: x / view.zoom + view.x, y: y / view.zoom + view.y })
export const toScreen = ({ x, y }: Point, view: View): Point => ({ x: (x - view.x) * view.zoom, y: (y - view.y) * view.zoom })
export const rectToScreen = (rect: Rect, view: View): Rect => ({ ...toScreen(rect, view), w: rect.w * view.zoom, h: rect.h * view.zoom })
export const part = (view: View, w: number, h: number): Rect => ({ x: view.x, y: view.y, w: w / view.zoom, h: h / view.zoom })

export function zoomed(view: View, zoom: number, at: Point): View {
  const next = Math.min(MOST, Math.max(LEAST, zoom))
  const fixed = toBoard(at, view)
  return { zoom: next, x: fixed.x - at.x / next, y: fixed.y - at.y / next }
}

export function fitted(rect: Rect, w: number, h: number, edge = 48, most = 1): View {
  const zoom = Math.min(most, Math.max(LEAST, Math.min((w - edge * 2) / Math.max(1, rect.w), (h - edge * 2) / Math.max(1, rect.h))))
  return { zoom, x: rect.x + rect.w / 2 - w / 2 / zoom, y: rect.y + rect.h / 2 - h / 2 / zoom }
}
