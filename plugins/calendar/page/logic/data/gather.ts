import type { ExportProgress } from '@/host/api'
import { having } from '@/host/shape'
import { asked, type Asking } from './patient'

const isProgress = having<ExportProgress>('id', 'share')

export type Gathering = Asking & { calendar: string | null; onShare: (share: number) => void }

export async function gather(how: Gathering): Promise<string> {
  let now: ExportProgress = await asked(how, '/exports', { calendar: how.calendar }, isProgress)
  const path = `/exports/${encodeURIComponent(now.id)}`
  while (now.share < 1) {
    how.onShare(now.share)
    now = await asked(how, path, {}, isProgress)
  }
  return path
}
