import { follow } from '@/host/link'

export function showEvent(uid: string, startMs: number): void {
  follow('open', { path: `?${new URLSearchParams({ event: uid, at: String(Math.floor(startMs / 1000)) }).toString()}` })
}
