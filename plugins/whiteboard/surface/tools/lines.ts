import type { Editor } from './editor.ts'
import { NOTE, START, made } from './style.ts'
import { freshId, round, type Thing } from '../model/thing.ts'

const MOST = 200
const SPACE = 24

export const linesOf = (text: string): string[] => text.split('\n').map((line) => line.replace(/^\s*(?:[-*•–]|\d{1,3}[.)])\s+/, '').trim()).filter((line) => line !== '')

export function asNotes(lines: readonly string[], { x, y }: { readonly x: number; readonly y: number }, me: string, look = START.note): Thing[] {
  const across = Math.min(6, Math.ceil(Math.sqrt(lines.length)))
  return lines.slice(0, MOST).map((text, at) => made('note', look, { id: freshId(), by: me, text, w: NOTE, h: NOTE, x: round(x + (at % across) * (NOTE + SPACE)), y: round(y + Math.floor(at / across) * (NOTE + SPACE)) }))
}

export function split(editor: Editor): void {
  const [thing] = editor.chosen
  if (!thing) return
  const notes = asNotes(linesOf(thing.text), { x: thing.x + thing.w + 2 * SPACE, y: thing.y }, editor.me, { ...START.note, ...editor.state.looks.note })
  if (notes.length > 0) editor.reveal(editor.add(notes))
}
