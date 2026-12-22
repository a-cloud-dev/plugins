import { describe, expect, test } from 'vitest'
import { PAGE_GAP, PAGE_PADDING, STRIP_POINTS, layoutPages, pageAtOffset, pointOnPage, scrollToReveal, stripsFor, visibleSlots } from './layout'

const A4 = { w: 595, h: 842, number: 1 }
const pages = Array.from({ length: 300 }, (_, index) => ({ ...A4, number: index + 1 }))

describe('page layout', () => {
  const layout = layoutPages(pages, 1, 1000)

  test('pages stack with the gap and are centred', () => {
    expect(layout.slots[0]?.top).toBe(PAGE_PADDING)
    expect(layout.slots[1]?.top).toBe(PAGE_PADDING + 842 + PAGE_GAP)
    expect(layout.slots[0]?.left).toBeCloseTo((1000 - 595) / 2)
    expect(layout.height).toBe(PAGE_PADDING * 2 + 300 * 842 + 299 * PAGE_GAP)
  })

  test('a narrow viewport scrolls horizontally instead of squeezing the page', () => {
    expect(layoutPages(pages, 2, 300).width).toBe(595 * 2 + PAGE_PADDING * 2)
  })

  test('only the pages near the viewport are returned, even in a 300 page document', () => {
    const near = visibleSlots(layout, 100 * 858, 900, 800)
    expect(near.length).toBeLessThan(5)
    expect(near.some((slot) => slot.index === 100)).toBe(true)
    expect(visibleSlots(layout, 0, 900, 800)[0]?.index).toBe(0)
  })

  test('strips cover only the visible band of a page, aligned to the strip grid', () => {
    const slot = layout.slots[0]
    if (!slot) throw new Error('no slot')
    const strips = stripsFor(slot, 1, 300, 600, 0)
    expect(strips.map((strip) => strip.index)).toEqual([1, 2, 3, 4])
    expect(strips.every((strip) => strip.y % STRIP_POINTS === 0)).toBe(true)
    const last = stripsFor(slot, 1, 0, 100000, 0).at(-1)
    expect((last?.y ?? 0) + (last?.h ?? 0)).toBe(842)
  })

  test('a point maps to a page and to page coordinates; the gap maps to the nearest page', () => {
    const slot = layout.slots[3]
    if (!slot) throw new Error('no slot')
    expect(pointOnPage(layout, 1, slot.left + 100, slot.top + 50)).toEqual({ page: 3, x: 100, y: 50 })
    expect(pointOnPage(layout, 1, 0, -500)).toBeNull()
    expect(pageAtOffset(layout, slot.top + 10)).toBe(3)
  })

  test('the caret is revealed with a margin only when it leaves the viewport', () => {
    const slot = layout.slots[0]
    if (!slot) throw new Error('no slot')
    expect(scrollToReveal(slot, 1, { top: 100, height: 20 }, 0, 600)).toBeNull()
    expect(scrollToReveal(slot, 1, { top: 700, height: 20 }, 0, 600)).toBeGreaterThan(0)
    expect(scrollToReveal(slot, 1, { top: 100, height: 20 }, 800, 600)).toBe(68)
  })
})
