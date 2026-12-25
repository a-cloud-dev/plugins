import type { KeyboardEvent } from 'react'
import type { Params } from '../core/session.ts'
import { lineChord, linesOf, ownChord } from './chords.ts'
import type { Then, Editing } from './editing.ts'
import { spanned, LAST_COL, LAST_ROW } from './names.ts'
import type { SheetSession } from './session.ts'
import type { Stage } from './stage.ts'

const STEPS: Record<string, readonly [number, number]> = { ArrowUp: [-1, 0], ArrowDown: [1, 0], ArrowLeft: [0, -1], ArrowRight: [0, 1] }
const NATIVE = new Set(['edit.copy', 'edit.cut', 'edit.paste', 'edit.beginEdit', 'file.save', 'file.open', 'file.new', 'file.print', 'file.close'])

const READING = new Set(['ui.goTo', 'ui.find', 'ui.showCell', 'ui.barHeight', 'ui.extend', 'ui.findNext', 'edit.selectAll', 'edit.goToSpecial'])

type Hands = { session: SheetSession; stage: Stage; editing: Editing; readOnly: boolean; run: (id: string, params?: Params) => void; list: () => void }

const then = (event: KeyboardEvent): Then | null => {
  if (event.key === 'Enter') return event.ctrlKey && event.shiftKey ? 'array' : event.ctrlKey || event.metaKey ? 'all' : event.shiftKey ? 'up' : 'down'
  if (event.key === 'Tab') return event.shiftKey ? 'left' : 'right'
  return null
}

function pointed({ editing, session, stage }: Hands, event: KeyboardEvent): boolean {
  const step = STEPS[event.key]
  const { now } = editing
  if (!step || !now || now.mode !== 'enter' || !editing.pointing) return false
  const [top, left, bottom, right] = now.point?.area ?? [...now.cell, ...now.cell]
  const anchor = event.shiftKey && now.point ? now.point.anchor : null
  const from = anchor ? [anchor[0] === top ? bottom : top, anchor[1] === left ? right : left] : [top, left]
  const row = Math.min(LAST_ROW, Math.max(0, (from[0] ?? 0) + step[0]))
  const col = Math.min(LAST_COL, Math.max(0, (from[1] ?? 0) + step[1]))
  editing.point(anchor ? spanned(anchor[0], anchor[1], row, col) : [row, col, row, col], anchor ?? [row, col])
  const line = (lines: readonly (readonly [number, number, number])[] | undefined, index: number) => lines?.find(([at]) => at === index)
  const { window } = session.store.get()
  const [r, c] = [line(window?.rows, row), line(window?.cols, col)]
  if (r && c) stage.reveal([c[1], r[1], c[2], r[2]])
  return true
}

function written(hands: Hands, event: KeyboardEvent): boolean {
  const { editing } = hands
  const { now } = editing
  if (!now) return false
  if (event.key === 'Escape') void editing.cancel()
  else if (event.key === 'F4') editing.turn()
  else if (event.key === 'F2') editing.settle()
  else if (event.key === 'Enter' && event.altKey) editing.put('\n', ...now.caret)
  else if (then(event)) void editing.commit(then(event) ?? 'down')
  else if (pointed(hands, event)) return true
  else if (STEPS[event.key] && now.mode === 'enter' && now.place === 'cell' && !event.shiftKey) {
    void editing.commit(({ ArrowUp: 'up', ArrowDown: 'down', ArrowLeft: 'left', ArrowRight: 'right' } as const)[event.key as 'ArrowUp'])
  } else return false
  return true
}

function moved({ session, stage, run }: Hands, event: KeyboardEvent): boolean {
  const far = event.ctrlKey || event.metaKey
  const step = STEPS[event.key]
  const { extending } = session.store.get()
  const extend = event.shiftKey || extending
  const by = (dr: number, dc: number, more: Params = {}) => run('selection.move', { dr, dc, extend, ...more })
  if (step && !event.altKey) by(...step, { jump: far })
  else if (event.key === 'Home') run('surface.home', { far, extend })
  else if (event.key === 'End' && far) run('edit.goToSpecial', { kind: 'lastCell' })
  else if ((event.key === 'PageDown' || event.key === 'PageUp') && !far) {
    const sign = event.key === 'PageDown' ? 1 : -1
    if (event.altKey) by(0, sign * 8)
    else by(sign * stage.rows(), 0)
  } else return false
  return true
}

const isGerman = () => document.documentElement.lang.startsWith('de')

const DATES: Record<string, () => string> = {
  ';': () => new Date().toLocaleDateString(document.documentElement.lang, { day: '2-digit', month: '2-digit', year: 'numeric' }),
  ':': () => new Date().toLocaleTimeString(document.documentElement.lang, { hour: '2-digit', minute: '2-digit' }),
}

function intoThing({ session, readOnly, run }: Hands, event: KeyboardEvent): boolean {
  const { chosen, window } = session.store.get()
  if (!chosen || readOnly || event.ctrlKey || event.metaKey || event.altKey || (event.key.length !== 1 && event.key !== 'F2')) return false
  const thing = window?.objects.find(({ kind, id }) => kind === chosen.kind && id === chosen.id)
  if (chosen.kind === 'shape' && !['Line', 'Arrow'].includes(thing?.shape ?? '')) {
    if (thing?.shape === 'Equation') run('ui.equation')
    else run('ui.shapeText', { typed: event.key === 'F2' ? '' : event.key })
  }
  return true
}

function chord({ session, readOnly, run }: Hands, { nativeEvent }: KeyboardEvent): boolean {
  const locale = isGerman() ? 'de' : 'en'
  const what = lineChord(nativeEvent)
  if (what) {
    const act = () => {
      const { view, status } = session.store.get()
      run(linesOf(what, { ranges: view.ranges, inTable: Boolean(status.table) }))
    }
    if (!readOnly) void session.settled().then(act)
    return true
  }
  const own = ownChord(nativeEvent, locale)
  if (own && (!readOnly || READING.has(own.id))) run(own.id, own.params)
  return own !== null
}

export function gridKey(given: Hands, event: KeyboardEvent): boolean {
  const run = (id: string, params?: Params) => given.editing.ready(() => given.run(id, params))
  const hands = { ...given, run }
  const { editing, session, readOnly, list } = hands
  if (editing.now) return written(hands, event)
  const far = event.ctrlKey || event.metaKey
  const next = then(event)
  const date = far ? DATES[event.key === '.' && isGerman() ? ';' : event.key] : undefined
  if (chord(hands, event)) return true
  if (moved(hands, event) || intoThing(hands, event)) return true
  if (next && !far) run('surface.step', { then: next })
  else if (event.key === 'Escape') {
    session.extend(false)
    session.choose(null)
    run('edit.clearClipboard')
  } else if (readOnly) {
    const found = session.keys.find(event.nativeEvent)
    if (!found || NATIVE.has(found.id) || session.commands.get(found.id)?.changes) return false
    run(found.id, found.params)
  } else if (event.key === 'F2') editing.begin(null, 'edit')
  else if (event.key === 'Backspace' && !far) editing.begin('', 'enter')
  else if (event.key === 'ArrowDown' && event.altKey) list()
  else if (date) editing.begin(date(), 'enter')
  else if (event.altKey && event.key === '=') run('formulas.autoSum')
  else if (event.key === ' ' && !far && !event.shiftKey) return false
  else {
    const found = session.keys.find(event.nativeEvent)
    if (!found || NATIVE.has(found.id)) return false
    run(found.id, found.params)
  }
  return true
}
