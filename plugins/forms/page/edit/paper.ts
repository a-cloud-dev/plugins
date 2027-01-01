import { apply, diff, type Doc } from '../shared/change.ts'
import type { Sheets } from '../shared/types.ts'

type Step = { from: Doc; to: Doc; field: string }
export type Paper = { rev: number; base: Doc; doc: Doc; past: Step[]; future: Step[] }

const MOST_STEPS = 100

export const opened = ({ rev, head, items }: Sheets): Paper => ({ rev, base: { head, items }, doc: { head, items }, past: [], future: [] })

export function edited(paper: Paper, doc: Doc, field = ''): Paper {
  const last = paper.past.at(-1)
  const goesOn = last !== undefined && field !== '' && last.field === field && paper.future.length === 0
  const step = { from: goesOn ? last.from : paper.doc, to: doc, field }
  const past = goesOn ? paper.past.slice(0, -1) : paper.past
  return { ...paper, doc, past: [...past, step].slice(-MOST_STEPS), future: [] }
}

export function undone(paper: Paper): Paper {
  const step = paper.past.at(-1)
  if (!step) return paper
  return { ...paper, doc: apply(paper.doc, diff(step.to, step.from)), past: paper.past.slice(0, -1), future: [...paper.future, { ...step, field: '' }] }
}

export function redone(paper: Paper): Paper {
  const step = paper.future.at(-1)
  if (!step) return paper
  return { ...paper, doc: apply(paper.doc, diff(step.from, step.to)), future: paper.future.slice(0, -1), past: [...paper.past, step] }
}

export function arrived(paper: Paper, { rev, head, items }: Sheets): Paper {
  if (rev < paper.rev) return paper
  const base = { head, items }
  return { ...paper, rev, base, doc: apply(base, diff(paper.base, paper.doc)) }
}

export function kept(paper: Paper, sent: Doc, before: Doc, rev: number): Paper {
  if (rev <= paper.rev) return paper
  return { ...paper, rev, base: apply(paper.base, diff(before, sent)) }
}
