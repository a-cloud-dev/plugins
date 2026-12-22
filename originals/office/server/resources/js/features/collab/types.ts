import type { CollabEvent, CollabParticipant, Focus } from '@/types/api'

export type Origin = 'local' | 'remote'

export type CollabStatus = 'connecting' | 'live' | 'offline' | 'view' | 'revoked' | 'reset'

export type Permission = 'view' | 'edit'

export type OpEvent = Extract<CollabEvent, { type: 'op' }>

export type CollabSnapshot = {
  status: CollabStatus
  permission: Permission
  you: CollabParticipant | null
  roster: CollabParticipant[]
  pending: number
  head: number
  saved: number
}

export type PendingOp = {
  id: string
  command: string
  params: unknown
  baseSeq: number
  applied: boolean
  sent: boolean
}

export type LockState = { held: boolean; by?: string; expiresAt: number }

export type Transport = {
  open: (url: string, signal: AbortSignal, onEvent: (event: CollabEvent) => void) => Promise<void>
  post: (url: string, body: unknown) => Promise<unknown>
  revision?: (fileId: number) => Promise<string>
  checkpoint?: (fileId: number, position: { epoch: number; upToSeq: number; revision: string }) => Promise<{ revision: string; upToSeq: number }>
  lock?: {
    acquire: (fileId: number, connection: string) => Promise<LockState>
    release: (fileId: number, connection: string) => Promise<void>
  }
}

export type Timers = {
  later: (run: () => void, ms: number) => () => void
}

export type FocusInput = Focus | null
