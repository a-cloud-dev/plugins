import { recordOf, type FormatState } from '@/ui/editor/model/formatState'

const FORMAT_FLAGS: Readonly<Record<string, string>> = {
  'format.bold': 'bold',
  'format.italic': 'italic',
  'format.underline': 'underline',
  'format.strikethrough': 'strike',
  'format.subscript': 'subscript',
  'format.superscript': 'superscript',
  'format.allCaps': 'caps',
  'format.smallCaps': 'smallCaps',
  'format.hidden': 'hidden',
}

const ALIGNMENTS: Readonly<Record<string, string>> = {
  'para.alignLeft': 'left',
  'para.alignCenter': 'center',
  'para.alignRight': 'right',
  'para.justify': 'justify',
}

export type ParagraphInfo = { style: string; align: string }

export function paragraphOf(state: FormatState): ParagraphInfo {
  const paragraph = recordOf(recordOf(state.inspect).paragraph)
  const direct = Array.isArray(paragraph.direct) ? paragraph.direct : []
  const align = direct.map(recordOf).find((entry) => entry.prop === 'align')?.value
  return { style: typeof paragraph.style === 'string' ? paragraph.style : 'Normal', align: typeof align === 'string' ? align : 'left' }
}

export function checked(state: FormatState, id: string): boolean | undefined {
  const flag = FORMAT_FLAGS[id]
  if (flag) return recordOf(state.format)[flag] === true
  const align = ALIGNMENTS[id]
  return align ? paragraphOf(state).align === align : undefined
}

export type StyleOption = { id: string; name: string }

export function quickStyles(state: FormatState): StyleOption[] {
  const list = Array.isArray(state.styles) ? state.styles : []
  return list.map(recordOf).flatMap((style) => (style.kind === 'paragraph' && style.quick === true && typeof style.id === 'string' && typeof style.name === 'string' ? [{ id: style.id, name: style.name }] : []))
}

export function fontSize(state: FormatState): number {
  const size = recordOf(state.format).size
  return typeof size === 'number' ? Math.round(size) : 11
}

export function fontName(state: FormatState): string {
  const name = recordOf(state.format).font
  return typeof name === 'string' && name.trim() !== '' ? name : 'Inter'
}

export function textColor(state: FormatState): string | null {
  const color = recordOf(state.format).color
  if (typeof color !== 'string' || color === 'auto' || color === '') return null
  return color.startsWith('#') ? color : `#${color}`
}

export function highlightName(state: FormatState): string | null {
  const value = recordOf(state.format).highlight
  return typeof value === 'string' && value !== '' && value !== 'none' ? value : null
}

export type Margins = { left: number; right: number; top: number; bottom: number }

export function marginsOf(state: FormatState): Margins | null {
  const section = recordOf(state.section)
  const { marginLeft: left, marginRight: right, marginTop: top, marginBottom: bottom } = section
  return typeof left === 'number' && typeof right === 'number' && typeof top === 'number' && typeof bottom === 'number' ? { left, right, top, bottom } : null
}
