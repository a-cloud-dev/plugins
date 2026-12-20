import type { JsonValue } from '@/types/api'

export type Line = { kind: 'same' | 'added' | 'removed'; text: string }

function textOf(node: JsonValue): string {
  if (typeof node !== 'object' || node === null || Array.isArray(node)) return ''
  if (typeof node.text === 'string') return node.text
  if (node.type === 'mention' || node.type === 'status') {
    const attrs = node.attrs
    return typeof attrs === 'object' && attrs !== null && !Array.isArray(attrs) ? String(attrs.label ?? attrs.text ?? '') : ''
  }
  return Array.isArray(node.content) ? node.content.map(textOf).join('') : ''
}

function blocks(node: JsonValue, out: string[]): void {
  if (typeof node !== 'object' || node === null || Array.isArray(node) || !Array.isArray(node.content)) return
  for (const child of node.content) {
    if (typeof child !== 'object' || child === null || Array.isArray(child)) continue
    const nested = Array.isArray(child.content) && child.content.some((entry) => typeof entry === 'object' && entry !== null && !Array.isArray(entry) && !('text' in entry) && entry.type !== 'mention' && entry.type !== 'status' && entry.type !== 'hardBreak')
    if (nested) blocks(child, out)
    else {
      const text = textOf(child).trim()
      if (text) out.push(text)
    }
  }
}

export function linesOf(model: JsonValue): string[] {
  const out: string[] = []
  if (typeof model === 'object' && model !== null && !Array.isArray(model)) blocks(model.doc ?? null, out)
  return out
}

export function diffLines(before: readonly string[], after: readonly string[]): Line[] {
  const table: number[][] = Array.from({ length: before.length + 1 }, () => new Array<number>(after.length + 1).fill(0))
  for (let i = before.length - 1; i >= 0; i -= 1) {
    for (let j = after.length - 1; j >= 0; j -= 1) {
      const row = table[i] ?? []
      row[j] = before[i] === after[j] ? (table[i + 1]?.[j + 1] ?? 0) + 1 : Math.max(table[i + 1]?.[j] ?? 0, row[j + 1] ?? 0)
    }
  }
  const lines: Line[] = []
  let i = 0
  let j = 0
  while (i < before.length || j < after.length) {
    if (i < before.length && j < after.length && before[i] === after[j]) {
      lines.push({ kind: 'same', text: after[j] ?? '' })
      i += 1
      j += 1
    } else if (j < after.length && (i === before.length || (table[i]?.[j + 1] ?? 0) >= (table[i + 1]?.[j] ?? 0))) {
      lines.push({ kind: 'added', text: after[j] ?? '' })
      j += 1
    } else {
      lines.push({ kind: 'removed', text: before[i] ?? '' })
      i += 1
    }
  }
  return lines
}
