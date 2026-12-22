import type { ToolItem } from './types'

export const TOOL_BUTTON_WIDTH = 32
export const TOOL_DROPDOWN_WIDTH = 52
export const TOOL_STEPPER_WIDTH = 128
export const TOOL_DIVIDER_WIDTH = 17
export const TOOL_GAP = 0
const TEXT_CHAR_WIDTH = 7.6
const TEXT_PADDING = 24

export function toolWidth(item: ToolItem): number {
  switch (item.kind) {
    case 'divider':
      return TOOL_DIVIDER_WIDTH
    case 'button':
      return TOOL_BUTTON_WIDTH
    case 'dropdown':
    case 'color':
      return TOOL_DROPDOWN_WIDTH
    case 'select':
    case 'custom':
      return item.width
    case 'stepper':
      return TOOL_STEPPER_WIDTH
    case 'text':
      return Math.ceil(item.label.length * TEXT_CHAR_WIDTH + TEXT_PADDING)
  }
}

export type Fitted = { shown: readonly ToolItem[]; hidden: readonly ToolItem[] }

function trimDividers(items: readonly ToolItem[]): readonly ToolItem[] {
  const out: ToolItem[] = []
  for (const item of items) {
    const last = out[out.length - 1]
    if (item.kind === 'divider' && (!last || last.kind === 'divider')) continue
    out.push(item)
  }
  const last = out[out.length - 1]
  return last && last.kind === 'divider' ? out.slice(0, -1) : out
}

export function fitToolbar(items: readonly ToolItem[], available: number, moreWidth: number): Fitted {
  const total = items.reduce((sum, item) => sum + toolWidth(item) + TOOL_GAP, 0)
  if (total <= available) return { shown: trimDividers(items), hidden: [] }
  let used = moreWidth + TOOL_GAP
  let cut = items.length
  for (const [index, item] of items.entries()) {
    used += toolWidth(item) + TOOL_GAP
    if (used > available) {
      cut = index
      break
    }
  }
  return { shown: trimDividers(items.slice(0, cut)), hidden: trimDividers(items.slice(cut)) }
}
