import { describe, expect, test } from 'vitest'
import { TOOL_GAP, fitToolbar, toolWidth } from './toolbarFit'
import type { ToolItem } from './types'

const button = (id: string): ToolItem => ({ kind: 'button', id, icon: 'add', label: id, onPress: () => undefined })
const divider = (id: string): ToolItem => ({ kind: 'divider', id })

describe('fitToolbar', () => {
  const items = [button('a'), button('b'), divider('d1'), button('c'), button('d')]

  test('shows everything when there is room', () => {
    const fitted = fitToolbar(items, 500, 32)
    expect(fitted.shown).toHaveLength(5)
    expect(fitted.hidden).toHaveLength(0)
  })

  test('moves the tail into the overflow and drops a dangling divider', () => {
    const room = 32 + TOOL_GAP + (toolWidth(button('probe')) + TOOL_GAP) * 2
    const fitted = fitToolbar(items, room, 32)
    expect(fitted.shown.map((item) => item.id)).toEqual(['a', 'b'])
    expect(fitted.hidden.map((item) => item.id)).toEqual(['c', 'd'])
  })

  test('shows only the overflow button when nothing fits', () => {
    const fitted = fitToolbar(items, 10, 32)
    expect(fitted.shown).toHaveLength(0)
    expect(fitted.hidden).toHaveLength(5)
  })
})
