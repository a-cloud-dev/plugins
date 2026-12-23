import { drawn, rowsOf } from './drawing.ts'
import { hasMarks } from './markup.ts'
import { plainRows } from './written.ts'

export type Format = 'bold' | 'italic' | 'strike' | 'code' | 'bullet' | 'number' | 'quote'

const COMMANDS: Partial<Record<Format, string>> = { bold: 'bold', italic: 'italic', strike: 'strikeThrough', bullet: 'insertUnorderedList', number: 'insertOrderedList' }
const PLACES: Partial<Record<Format, string>> = { code: 'code', quote: 'blockquote' }
export const FORMATS: readonly Format[] = ['bold', 'italic', 'strike', 'code', 'bullet', 'number', 'quote']
const SIGNED: Record<string, Format> = { '*': 'bold', _: 'italic', '~': 'strike', '`': 'code', '**': 'bold', __: 'bold', '~~': 'strike' }
const CLOSED = /(?:^|\s)(\*\*|__|~~|[*_~`])([^\s*_~`](?:[^*_~`]*[^\s*_~`])?)\1$/

const run = (command: string, value?: string): boolean => document.execCommand(command, false, value)

const escaped = (text: string): string => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')

function near(place: string): Element | null {
  const at = getSelection()?.anchorNode
  const element = at instanceof Element ? at : at?.parentElement
  return element?.closest(`[contenteditable] ${place}`) ?? null
}

export const formatsHere = (): Format[] =>
  FORMATS.filter((format) => {
    const command = COMMANDS[format]
    return command === undefined ? near(PLACES[format] ?? '') !== null : document.queryCommandState(command)
  })

function toggleCode(): void {
  const selection = getSelection()
  const code = near('code')
  if (!selection) return
  if (code) {
    const text = code.textContent ?? ''
    selection.selectAllChildren(code.parentElement?.childNodes.length === 1 ? (code.parentElement ?? code) : code)
    selection.getRangeAt(0).selectNode(code)
    run('insertHTML', escaped(text) || '\u200b')
    return
  }
  const text = selection.toString()
  run('insertHTML', `<code>${escaped(text) || '\u200b'}</code>${text === '' ? '' : '\u200b'}`)
}

export function format(name: Format): void {
  const command = COMMANDS[name]
  if (command !== undefined) run(command)
  else if (name === 'code') toggleCode()
  else if (near('blockquote')) run('formatBlock', 'div')
  else run('formatBlock', 'blockquote')
}

export function beforeCaret(field: HTMLElement): string {
  const selection = getSelection()
  if (!selection || selection.rangeCount === 0 || !field.contains(selection.anchorNode)) return ''
  const caret = selection.getRangeAt(0)
  const range = document.createRange()
  range.setStart(field, 0)
  range.setEnd(caret.startContainer, caret.startOffset)
  return plainRows(rowsOf(range.cloneContents()))
}

function selectBack(count: number): void {
  for (let step = 0; step < count; step += 1) getSelection()?.modify('extend', 'backward', 'character')
}

export const type = (text: string): boolean => run('insertText', text)

export function withoutStyle(): void {
  for (const style of formatsHere()) if (COMMANDS[style] !== undefined) format(style)
}

export function paste(text: string): void {
  if (near('code') || near('pre') || !hasMarks(text)) return void type(text)
  const rows = drawn(text)
  const [only] = rows
  const html = rows.length === 1 && only?.tagName === 'DIV' ? only.innerHTML : rows.map((row) => row.outerHTML).join('')
  run('insertHTML', html)
}

export function replaceBefore(before: string, next: string): void {
  let same = 0
  while (same < before.length && before[same] === next[same]) same += 1
  selectBack([...before.slice(same)].length)
  type(next.slice(same))
}

const rowBefore = (field: HTMLElement): string => beforeCaret(field).split('\n').at(-1) ?? ''

export function startsRow(field: HTMLElement): boolean {
  const row = rowBefore(field)
  const wanted: Format | null = row === '-' || row === '*' ? 'bullet' : /^1[.)]$/.test(row) ? 'number' : row === '>' ? 'quote' : null
  if (wanted === null || near('li') || near('blockquote') || near('pre')) return false
  selectBack(row.length)
  run('delete')
  format(wanted)
  return true
}

export function closesSign(field: HTMLElement): void {
  const [, sign = '', body = ''] = CLOSED.exec(rowBefore(field)) ?? []
  const wanted = SIGNED[sign]
  if (wanted === undefined || near('code') || near('pre')) return
  selectBack([...body].length + 2 * sign.length)
  type(body)
  selectBack([...body].length)
  if (!formatsHere().includes(wanted)) format(wanted)
  getSelection()?.collapseToEnd()
  if (wanted !== 'code' && formatsHere().includes(wanted)) format(wanted)
}

export function newLine(field: HTMLElement): void {
  const isEmpty = rowBefore(field) === ''
  if (near('li')) run('insertParagraph')
  else if (near('blockquote') && isEmpty) run('formatBlock', 'div')
  else if (near('pre')) type('\n')
  else run('insertParagraph')
}

export function caretToEnd(field: HTMLElement): void {
  const selection = getSelection()
  selection?.selectAllChildren(field)
  selection?.collapseToEnd()
}
