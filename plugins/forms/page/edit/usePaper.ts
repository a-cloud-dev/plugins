import { useAct, useEffect, useRef, useState } from '@a-cloud/ui'
import { put } from '../generated.ts'
import { apply, diff, isNothing, type Doc } from '../shared/change.ts'
import type { Sheets } from '../shared/types.ts'
import { arrived, edited, kept, opened, redone, undone } from './paper.ts'

const PAUSE = 700

export type Desk = {
  doc: Doc
  edit: (doc: Doc, field?: string) => void
  undo: (() => void) | null
  redo: (() => void) | null
  state: 'saved' | 'saving' | 'failed'
  reason: string
  again: () => void
  takeBack: (from: Doc, to: Doc) => void
}

export function usePaper(form: number, sheets: Sheets): Desk {
  const { ask, message } = useAct()
  const [paper, setPaper] = useState(() => opened(sheets))
  const [isFailed, setFailed] = useState(false)
  const [turn, setTurn] = useState(0)
  const isSending = useRef(false)
  const latest = useRef(paper)
  latest.current = paper
  useEffect(() => setPaper((held) => arrived(held, sheets)), [sheets])

  const change = diff(paper.base, paper.doc)
  const isWaiting = !isNothing(change)
  const send = async () => {
    const { base, doc } = latest.current
    isSending.current = true
    const saved = await ask<{ rev: number }>('put', put(`/forms/${form}/paper`), diff(base, doc))
    isSending.current = false
    setFailed(saved === undefined)
    if (saved === undefined) return
    setPaper((held) => kept(held, doc, base, saved.rev))
    if (latest.current.doc !== doc) setTurn((count) => count + 1)
  }
  useEffect(() => {
    if (!isWaiting || isSending.current) return
    const timer = setTimeout(() => void send(), PAUSE)
    return () => clearTimeout(timer)
  }, [paper.doc, turn])

  return {
    doc: paper.doc,
    edit: (doc, field) => setPaper((held) => edited(held, doc, field)),
    undo: paper.past.length > 0 ? () => setPaper(undone) : null,
    redo: paper.future.length > 0 ? () => setPaper(redone) : null,
    state: isFailed ? 'failed' : isWaiting ? 'saving' : 'saved',
    reason: isFailed ? message : '',
    again: () => setTurn((count) => count + 1),
    takeBack: (from, to) => setPaper((held) => edited(held, apply(held.doc, diff(to, from)))),
  }
}
