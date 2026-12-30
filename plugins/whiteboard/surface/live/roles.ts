import type { LiveHandlers, LiveRoom } from '@a-cloud/ui/surface'
import type { Bell } from '../core/bell.ts'
import type { Store } from '../core/store.ts'
import type { Board } from '../model/board.ts'
import type { Changes } from '../model/change.ts'
import type { Plain, Thing } from '../model/thing.ts'
import type { Log } from './log.ts'
import type { Members } from './members.ts'
import type { Sender } from './sender.ts'

export type Content = { readonly version: string; readonly things: readonly Thing[]; readonly meta: Plain }
export type Stored = { readonly outcome: 'saved' | 'conflict' | 'refused' | 'failed' | 'missing'; readonly version: string | null }
export type Shelf = {
  readonly load: () => Promise<Content>
  readonly store: (content: Omit<Content, 'version'>, version: string) => Promise<Stored>
}
export type State = 'opening' | 'open' | 'cut' | 'closed'
export type Closed = Parameters<NonNullable<LiveHandlers['onClosed']>>[0]
export type Look = { readonly state: State; readonly saved: 'saved' | 'waiting' | 'refused' | 'failed' | 'missing'; readonly writes: boolean; readonly refused: number; readonly left: boolean; readonly closed: Closed | null }
export type Times = { readonly flush: number; readonly rest: number; readonly longest: number; readonly known: number; readonly retry: number }
export type Join = (handlers: LiveHandlers) => Promise<LiveRoom>

export type Shared = {
  readonly board: Board
  readonly shelf: Shelf
  readonly log: Log
  readonly bell: Bell
  readonly members: Members
  readonly sender: Sender
  readonly store: Store<Look>
  readonly times: Times
  readonly live: () => LiveRoom | null
  readonly isSettled: () => boolean
  readonly refused: (changes: Changes) => void
}
export const BATCH = 60_000
