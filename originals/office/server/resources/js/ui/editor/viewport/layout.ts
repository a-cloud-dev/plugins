import type { PageBox } from '../engine/types'

export const PX_PER_PT = 96 / 72
export const PAGE_GAP = 16
export const PAGE_PADDING = 16
export const STRIP_POINTS = 192

export type Slot = { index: number; top: number; left: number; width: number; height: number }

export type PageLayout = { slots: readonly Slot[]; width: number; height: number }

export type Strip = { page: number; index: number; y: number; h: number }

export function layoutPages(pages: readonly PageBox[], css: number, viewportWidth: number): PageLayout {
  const widest = pages.reduce((most, page) => Math.max(most, page.w * css), 0)
  const width = Math.max(viewportWidth, widest + PAGE_PADDING * 2)
  let top = PAGE_PADDING
  const slots = pages.map((page, index) => {
    const slot = { index, top, left: Math.max(PAGE_PADDING, (width - page.w * css) / 2), width: page.w * css, height: page.h * css }
    top += slot.height + PAGE_GAP
    return slot
  })
  return { slots, width, height: top - PAGE_GAP + PAGE_PADDING }
}

export function visibleSlots(layout: PageLayout, scrollTop: number, viewportHeight: number, overscan: number): readonly Slot[] {
  const from = scrollTop - overscan
  const to = scrollTop + viewportHeight + overscan
  const slots = layout.slots
  let low = 0
  let high = slots.length
  while (low < high) {
    const middle = (low + high) >> 1
    const slot = slots[middle]
    if (slot && slot.top + slot.height < from) low = middle + 1
    else high = middle
  }
  const found: Slot[] = []
  for (let at = low; at < slots.length; at += 1) {
    const slot = slots[at]
    if (!slot || slot.top > to) break
    found.push(slot)
  }
  return found
}

export function stripsFor(slot: Slot, css: number, scrollTop: number, viewportHeight: number, margin: number): Strip[] {
  const pageHeight = slot.height / css
  const from = Math.max(0, (scrollTop - margin - slot.top) / css)
  const to = Math.min(pageHeight, (scrollTop + viewportHeight + margin - slot.top) / css)
  const strips: Strip[] = []
  for (let index = Math.floor(from / STRIP_POINTS); index * STRIP_POINTS < to; index += 1) {
    const y = index * STRIP_POINTS
    strips.push({ page: slot.index, index, y, h: Math.min(STRIP_POINTS, pageHeight - y) })
  }
  return strips
}

export function stripKey(strip: Strip): string {
  return `${strip.page}:${strip.index}`
}

export function pointOnPage(layout: PageLayout, css: number, x: number, y: number): { page: number; x: number; y: number } | null {
  const slot = layout.slots.find((candidate) => y >= candidate.top - PAGE_GAP / 2 && y <= candidate.top + candidate.height + PAGE_GAP / 2)
  if (!slot) return null
  return { page: slot.index, x: (x - slot.left) / css, y: (y - slot.top) / css }
}

export function scrollToReveal(slot: Slot, css: number, box: { top: number; height: number }, scrollTop: number, viewportHeight: number): number | null {
  const top = slot.top + box.top * css
  const bottom = top + box.height * css
  const margin = 48
  if (top - margin < scrollTop) return Math.max(0, top - margin)
  if (bottom + margin > scrollTop + viewportHeight) return bottom + margin - viewportHeight
  return null
}

export function pageAtOffset(layout: PageLayout, offset: number): number {
  const found = layout.slots.find((slot) => slot.top + slot.height + PAGE_GAP / 2 >= offset)
  return found ? found.index : Math.max(0, layout.slots.length - 1)
}
