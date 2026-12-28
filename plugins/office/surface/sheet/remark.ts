import type { FrameState, Model } from './model.ts'
import { sheetPrefix } from './names.ts'
import type { Frame } from './types.ts'

export type Held = { gone: boolean; changed: boolean; sheet: number; cell: string; frame: Frame | null; kind: 'note' | 'comment' | 'reply'; author: string | null; text: string | null }
export type Writing = { text: string; round: number; isNote: boolean; isRead: boolean }

type Place = Pick<Model, 'session' | 'change'>

export const rewrite =
  (step: (writing: Writing) => Partial<Writing>) =>
  ({ remark }: FrameState): Partial<FrameState> => ({ remark: remark && { ...remark, ...step(remark) } })

export function hold({ session, change }: Place, isNote: boolean, { text, round }: Pick<Writing, 'text' | 'round'>): void {
  change({ remark: { text, round: round + 1, isNote, isRead: false } })
  void session.run('surface.hold', { note: isNote }).then((held) => held || change({ remark: null }))
}

export function beginRemark(model: Model, isNote: boolean): void {
  const { session, change, state } = model
  const { remark } = model.frame
  if (!remark?.text.trim()) return hold(model, isNote, { text: '', round: remark?.round ?? 0 })
  change({ remark: { ...remark, round: remark.round + 1 } })
  void session.ask<Held>('surface.held').then((held) => {
    if (held && !held.gone) void session.run('edit.goTo', { reference: `${sheetPrefix(state.view.sheets[held.sheet]?.name ?? '')}${held.cell}` })
  })
}
