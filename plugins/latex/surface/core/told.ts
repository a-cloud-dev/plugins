import type { Json } from '@a-cloud/ui/protocol'
import type { LiveMember } from '@a-cloud/ui/surface'
import type { Arrived } from './shared.ts'

export type Place = { file: string; from: number; to: number } | null

export type Told = {
  onArrived: (arrived: readonly Arrived[]) => void
  onState: () => void
  onPeople: (members: readonly LiveMember[]) => void
  onSignal?: (from: string, data: Json) => void
  onSettled: (hasWritten: boolean) => void
  onClosed: (reason: string) => void
}
