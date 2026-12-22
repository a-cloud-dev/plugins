import { recordOf, type FormatState } from '@/ui/editor/model/formatState'

const ALIGNMENTS: Readonly<Record<string, string>> = { 'home.alignLeft': 'Left', 'home.alignCenter': 'Center', 'home.alignRight': 'Right' }

export function checked(state: FormatState, id: string): boolean | undefined {
  const style = recordOf(recordOf(state.cell).style)
  const font = recordOf(style.font)
  if (id === 'home.bold') return font.bold === true
  if (id === 'home.italic') return font.italic === true
  if (id === 'home.underline') return font.underline !== undefined && font.underline !== 'None'
  if (id === 'home.strikethrough') return font.strike === true
  if (id === 'home.wrapText') return recordOf(style.align).wrap === true
  const align = ALIGNMENTS[id]
  return align ? recordOf(style.align).h === align : undefined
}
