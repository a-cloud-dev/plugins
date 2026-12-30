import type { Desk } from './desk.ts'
import type { Editor } from './editor.ts'
import type { Pointer } from './pointer.ts'
import { shifted } from '../model/arrange.ts'
import type { Tool } from './style.ts'
import { joinTowards, placeHere, resized } from './typing.ts'

const TOOLS: Readonly<Record<string, Tool>> = { v: 'select', h: 'hand', n: 'note', t: 'text', s: 'shape', r: 'shape', l: 'line', a: 'line', p: 'pen', m: 'marker', e: 'eraser', f: 'frame', c: 'comment' }
const ARROWS: Readonly<Record<string, readonly [-1 | 0 | 1, -1 | 0 | 1]>> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }

export type Acts = { readonly [name: string]: () => void }

function withMod(event: KeyboardEvent, desk: Desk, acts: Acts): (() => void) | null {
  const { editor } = desk
  const key = event.key.toLowerCase()
  const arrow = ARROWS[event.key]
  if (arrow) return () => joinTowards(desk, { x: arrow[0], y: arrow[1] })
  const { shiftKey: shift, altKey: alt, code } = event
  if (key === 'z') return () => (shift ? editor.redo() : editor.undo())
  if (key === 'y') return () => editor.redo()
  if (key === 'a') return () => editor.choose(editor.board.all().flatMap(({ id, locked }) => (locked ? [] : [id])))
  if (key === 'd') return () => void editor.duplicate()
  if (key === 'g') return () => (shift ? editor.ungroup() : editor.group())
  if (key === 'l' && shift) return () => editor.lock(!editor.chosen.every(({ locked }) => locked))
  if (code === 'BracketRight') return () => editor.order(shift || alt ? 'front' : 'up')
  if (code === 'BracketLeft') return () => editor.order(shift || alt ? 'back' : 'down')
  if (key === '=' || key === '+') return () => editor.zoom(1.25)
  if (key === '-') return () => editor.zoom(0.8)
  if (key === '0') return () => editor.zoom(1 / editor.stage.view.zoom)
  if (key === 's') return () => undefined
  if (key === 'f') return acts.find ?? null
  if (key === 'p') return acts.print ?? null
  return null
}

function walk(editor: Editor, isBack: boolean): void {
  const row = [...editor.board.all()].sort((first, second) => first.y - second.y || first.x - second.x)
  if (row.length === 0) return
  const at = row.findIndex(({ id }) => editor.state.chosen.has(id))
  const next = row[at < 0 ? (isBack ? row.length - 1 : 0) : (at + (isBack ? -1 : 1) + row.length) % row.length]
  if (!next) return
  editor.choose([next.id])
  editor.reveal([next])
}

function plain(event: KeyboardEvent, desk: Desk, acts: Acts): (() => void) | null {
  const { editor } = desk
  const { chosen } = editor.state
  const arrow = ARROWS[event.key]
  if (arrow && event.altKey) return () => editor.patch(resized(editor.chosen, { x: arrow[0], y: arrow[1] }), event.repeat)
  if (arrow && chosen.size > 0) {
    const step = event.shiftKey ? 10 : 1
    return () => editor.patch(shifted(editor.withContents(editor.chosen).filter(({ locked }) => !locked), arrow[0] * step, arrow[1] * step), event.repeat)
  }
  if (arrow) {
    const { stage } = editor
    return () => stage.look({ ...stage.view, x: stage.view.x + (arrow[0] * 80) / stage.view.zoom, y: stage.view.y + (arrow[1] * 80) / stage.view.zoom })
  }
  if (event.key === 'Tab') return leaving.now ? null : () => walk(editor, event.shiftKey)
  if (event.key === 'Delete' || event.key === 'Backspace') return () => editor.remove()
  if (event.key === 'Enter' && chosen.size === 0) return () => (editor.state.tool === 'comment' ? acts.comment?.() : void placeHere(desk))
  if (event.key === 'Enter' && chosen.size === 1) return () => editor.edit([...chosen][0] ?? null)
  if (event.key === 'PageDown') return () => editor.order('back')
  if (event.key === 'PageUp') return () => editor.order('front')
  if (event.code === 'Digit1' && (event.shiftKey || event.altKey)) return () => editor.show()
  if (event.code === 'Digit2' && (event.shiftKey || event.altKey)) return () => editor.show(chosen.size > 0 ? editor.chosen : undefined, 2)
  if (event.key === '+' || event.key === '-') return () => editor.zoom(event.key === '+' ? 1.25 : 0.8)
  const tool = event.altKey ? undefined : TOOLS[event.key.toLowerCase()]
  return tool ? () => editor.use(tool, event.shiftKey) : null
}

const leaving = { now: false }

const isTyping = (target: EventTarget | null): boolean => target instanceof HTMLElement && (target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName))
const isControl = (target: EventTarget | null): boolean => target instanceof HTMLElement && target.closest('button, a, [role=menu], [role=dialog], [role=listbox]') !== null

export function listen(desk: Desk, pointer: Pointer, acts: Acts): () => void {
  const { editor } = desk
  const down = (event: KeyboardEvent): void => {
    if (event.defaultPrevented || isTyping(event.target) || event.isComposing) return
    const isMod = event.ctrlKey || event.metaKey
    if (isControl(event.target) && !isMod && ['Enter', ' ', 'Tab', 'ArrowDown', 'ArrowUp', 'ArrowLeft', 'ArrowRight', 'Escape'].includes(event.key)) return
    if (event.key === ' ') {
      event.preventDefault()
      return pointer.space(true)
    }
    if (event.key === 'Escape') {
      if (!pointer.stop()) {
        leaving.now = editor.state.chosen.size === 0
        if (acts.escape && editor.state.tool === 'select' && editor.state.chosen.size === 0) acts.escape()
        editor.use('select')
        editor.choose([])
      }
      return
    }
    if (event.key !== 'Tab') leaving.now = false
    const run = isMod ? withMod(event, desk, acts) : plain(event, desk, acts)
    if (!run) return
    event.preventDefault()
    run()
  }
  const up = (event: KeyboardEvent): void => {
    if (event.key === ' ') pointer.space(false)
  }
  addEventListener('keydown', down)
  addEventListener('keyup', up)
  return () => {
    removeEventListener('keydown', down)
    removeEventListener('keyup', up)
  }
}
