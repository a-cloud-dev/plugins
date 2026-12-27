import type { Occurrence } from '@/app/engine/occurrence'
import { GoToDate } from './GoToDate.tsx'
import { Forward, Write } from './Passing.tsx'

export type Shown = { kind: 'goto' } | { kind: 'forward' | 'write'; occurrence: Occurrence }

type Props = { shown: Shown | null; day: number; onGo: (day: number) => void; tell: (message: string) => void; onClose: () => void }

export function Overlay({ shown, day, onGo, tell, onClose }: Props) {
  if (shown === null) return null
  if (shown.kind === 'goto') return <GoToDate day={day} onGo={onGo} onClose={onClose} />
  const Passing = shown.kind === 'forward' ? Forward : Write
  return <Passing occurrence={shown.occurrence} tell={tell} onClose={onClose} />
}
