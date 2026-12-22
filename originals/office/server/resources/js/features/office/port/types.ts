export type BlockedReason = 'locked' | 'viewer' | 'too_large' | 'rejected'

export type SaveRequest<Change> = { revision: string; change: Change; isCheckpoint: boolean }

export type SaveOutcome =
  | { kind: 'saved'; revision: string }
  | { kind: 'conflict' }
  | { kind: 'blocked'; reason: BlockedReason }
  | { kind: 'failed' }

export type OfficePort<Model, Change> = {
  loadModel: () => Promise<Model>
  save: (request: SaveRequest<Change>) => Promise<SaveOutcome>
}

export type SaveStatus =
  | { kind: 'saved' }
  | { kind: 'dirty' }
  | { kind: 'saving' }
  | { kind: 'retrying'; attempt: number }
  | { kind: 'conflict' }
  | { kind: 'blocked'; reason: BlockedReason }

export type Scheduler = {
  later: (run: () => void, ms: number) => () => void
  now: () => number
}

export const SAVE_TIMING = { debounceMs: 1500, retryBaseMs: 4000, retryMaxMs: 30_000 } as const
export const DEFAULT_CHECKPOINT_SECONDS = 600
