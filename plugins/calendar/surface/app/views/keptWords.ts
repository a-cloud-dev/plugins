import { useState, type Dispatch } from 'react'
import type { Occurrence } from '../engine/occurrence'
import { draftFromOccurrence, type EditorDraft } from '../state/editorDraft'
import type { CalendarStore } from '../state/store'
import type { Place, ViewAction } from '../state/viewState'

type Kept = { draft: EditorDraft; base: EditorDraft | null; place: Place; commit: object | null }

export class KeptWords {
  private kept: Kept | null = null

  constructor(
    private readonly store: Pick<CalendarStore, 'getState'>,
    private readonly open: (kept: Omit<Kept, 'commit'>) => void,
  ) {}

  hold(written: Omit<Kept, 'commit'>, save: () => void): void {
    this.kept = { ...written, commit: null }
    this.sent(save)
  }

  sent(save: () => void): void {
    const before = this.store.getState().lastAction
    save()
    const { lastAction } = this.store.getState()
    if (this.kept && lastAction !== before) this.kept = { ...this.kept, commit: lastAction }
  }

  isRefused(): boolean {
    return this.kept !== null && this.kept.commit !== null && this.kept.commit === this.store.getState().lastAction
  }

  reopen(): void {
    const { kept } = this
    this.kept = null
    if (kept) this.open({ draft: kept.draft, base: kept.base, place: kept.place })
  }
}

export function useKeptWords(store: CalendarStore, dispatch: Dispatch<ViewAction>): KeptWords {
  const [words] = useState(() => new KeptWords(store, (kept) => dispatch({ type: 'reopen', ...kept })))
  return words
}

export function isChangedByOthers(base: EditorDraft | null, editing: Occurrence | undefined, displayZone: string): boolean {
  if (!base || !editing || base.occurrenceId === null) return false
  return JSON.stringify(draftFromOccurrence(editing, displayZone)) !== JSON.stringify(base)
}
