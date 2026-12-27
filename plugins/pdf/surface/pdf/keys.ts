import { useEffect } from 'react'
import { APPLE, type Speak } from '../core/words.ts'
import { step } from './finding.ts'
import { readIn, takeTool, turnTo, type Host } from './host.ts'
import { removeComment } from './layers/Annotations.tsx'
import { markOrTake } from './layers/Marks.tsx'
import { nextArea } from './areas.ts'
import { stepped } from './layout.ts'
import { backOne, endPath } from './measuring.ts'
import { replaceIn } from './replacing.ts'
import { sameComment, type Tool } from './model.ts'

const TOOLS: Record<string, Tool> = { v: 'select', h: 'hand', s: 'note', u: 'highlight', d: 'draw', x: 'text', e: 'erase' }

const zoomed = ({ frame }: Host, way: 1 | -1) => frame.set({ fit: null, zoom: stepped(frame.get().zoom, way) })

function held(host: Host, key: string, shift: boolean): boolean {
  const { frame, session, saving, print } = host
  const all = () => {
    const pages = session.store.get().view.pages.length
    void session.select({ page: 0, x: 0, y: 0 }, { page: pages - 1, x: 1e6, y: 1e6 }, 'page')
  }
  const runs: Record<string, () => unknown> = {
    z: () => (shift ? session.redo() : session.undo()),
    y: () => session.redo(),
    s: () => saving.now(),
    d: () => frame.set({ dialog: 'about' }),
    p: () => (session.store.get().view.state?.allows.print ?? true) && print(),
    f: () => frame.set({ search: { ...frame.get().search, open: true } }),
    g: () => step(host, shift ? -1 : 1),
    a: all,
    h: () => (shift ? replaceIn(host) : readIn(host, !frame.get().reading)),
    '+': () => zoomed(host, 1),
    '=': () => zoomed(host, 1),
    '-': () => zoomed(host, -1),
    '0': () => frame.set({ fit: 'page' }),
    '1': () => frame.set({ fit: null, zoom: 1 }),
    '2': () => frame.set({ fit: 'width' }),
  }
  const run = runs[key]
  if (!run) return false
  void run()
  return true
}

const WAYS: Record<string, 1 | -1> = { PageDown: 1, PageUp: -1 }
const ASIDE: Record<string, 1 | -1> = { ArrowRight: 1, ArrowLeft: -1 }

function sideways(): boolean {
  const pages = document.querySelector('.pages')
  return !pages || document.activeElement !== pages || pages.scrollWidth > pages.clientWidth
}

function onPath(host: Host, key: string, say: Speak): boolean {
  if (!host.frame.get().path?.points.length) return false
  if (key === 'Backspace') return backOne(host)
  if (key === 'Enter') void endPath(host, say)
  else if (key === 'Escape') host.frame.set({ path: null })
  else return false
  return true
}

function plain(host: Host, key: string): boolean {
  const { frame, session, go } = host
  const { comment, reading } = frame.get()
  const last = session.store.get().view.pages.length - 1
  const chosen = session.store.get().view.comments.find((entry) => sameComment(entry, comment))
  if ((key === 'Delete' || key === 'Backspace') && chosen && host.file.writable) {
    removeComment(host, chosen)
    return true
  }
  const way = WAYS[key] ?? (sideways() ? undefined : ASIDE[key])
  if (way) {
    turnTo(host, way)
    return true
  }
  const goals: Record<string, number> = { Home: 0, End: last }
  const goal = goals[key]
  if (goal !== undefined) {
    go({ page: goal })
    return true
  }
  if (key === 'Escape' && reading) {
    readIn(host, false)
    return true
  }
  if (key === 'Escape') {
    takeTool(host, 'select')
    return true
  }
  const tool = TOOLS[key.toLowerCase()]
  if (!tool || (!host.file.writable && tool !== 'select' && tool !== 'hand')) return false
  markOrTake(host, tool)
  return true
}

const APPLE_LINES: Record<string, 'backward' | 'forward'> = { Home: 'backward', End: 'forward' }

function alongLine(event: KeyboardEvent): boolean {
  const way = APPLE_LINES[event.key]
  if (!APPLE || !way || event.metaKey || event.ctrlKey || event.altKey) return false
  document.getSelection()?.modify(event.shiftKey ? 'extend' : 'move', way, 'lineboundary')
  return true
}

const inside = (event: Event, fields: string): boolean => event.target instanceof Element && event.target.matches(fields)

export function useKeys(host: Host, say: Speak): void {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || document.querySelector('dialog[open]')) return
      const inField = inside(event, 'input:not(.tick), textarea, select')
      const key = event.key.toLowerCase()
      const mod = event.ctrlKey || event.metaKey
      if (event.key === 'F6') {
        event.preventDefault()
        return nextArea(event.shiftKey ? -1 : 1)
      }
      const done = mod ? (!inField || (['p', 's', 'f', 'd'].includes(key) || (key === 'h' && event.shiftKey))) && held(host, key, event.shiftKey) : !inField && !event.altKey && (onPath(host, event.key, say) || plain(host, event.key))
      if (done) event.preventDefault()
    }
    const onCopy = (event: ClipboardEvent) => {
      const { chosen, view } = host.session.store.get()
      if (!chosen || inside(event, 'input, textarea') || view.state?.allows.copy === false) return
      event.preventDefault()
      event.clipboardData?.setData('text/plain', chosen.text)
    }
    const onLeft = ({ target }: FocusEvent) =>
      requestAnimationFrame(() => {
        if (document.activeElement === document.body && target instanceof Element && !target.isConnected) document.querySelector<HTMLElement>('.pages')?.focus({ preventScroll: true })
      })
    const onLine = (event: KeyboardEvent) => {
      if (inside(event, 'textarea, input:not(.tick)') && alongLine(event)) event.preventDefault()
    }
    addEventListener('keydown', onLine, true)
    addEventListener('focusout', onLeft)
    addEventListener('keydown', onKeyDown)
    addEventListener('copy', onCopy)
    return () => {
      removeEventListener('keydown', onLine, true)
      removeEventListener('focusout', onLeft)
      removeEventListener('keydown', onKeyDown)
      removeEventListener('copy', onCopy)
    }
  }, [host, say])
}
