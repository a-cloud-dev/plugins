import type { LiveHandlers, LiveRoom } from '@a-cloud/ui/surface'

export type Bytes = Uint8Array<ArrayBuffer>
export type Kept = { outcome: string; version: string | null }
export type Desk = {
  run: (id: string, params?: Record<string, unknown>) => Promise<unknown>
  agreed: (sent: boolean) => Promise<Bytes>
  renew: (bytes: Bytes, alone: boolean) => Promise<void>
}
export type Shelf = {
  store: (bytes: Bytes, version: string) => Promise<Kept>
  now: () => Promise<string>
  fresh: () => Promise<{ version: string; bytes: Bytes }>
  known: (version: string) => void
}
export type Told = { onWork: () => void; onClash: () => void; onStale: () => void; onCut: (isCut: boolean) => void; onShut: (reason: string) => void; onLocked: () => void }
export type Handlers = LiveHandlers
export type Joining = (handlers: LiveHandlers) => Promise<LiveRoom>
