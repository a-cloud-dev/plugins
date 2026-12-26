import type { TabKind } from '../session.ts'
import type { Words } from '../../core/words.ts'

export const KINDS: readonly (readonly [TabKind, Words])[] = [
  ['left', ['Left', 'Links']],
  ['center', ['Centred', 'Zentriert']],
  ['right', ['Right', 'Rechts']],
  ['decimal', ['Decimal', 'Dezimal']],
  ['bar', ['Bar', 'Senkrechter Strich']],
]

const PATHS: Record<TabKind, string> = { left: 'M3.5 1v7H9', center: 'M5.5 1v7M1 8h9', right: 'M7.5 1v7H2', decimal: 'M5.5 1v7M1 8h9M8.5 4v1.5', bar: 'M5.5 0v10', clear: '' }

export const Sign = ({ kind }: { kind: TabKind }) => (
  <svg viewBox="0 0 11 10" width="11" height="10" fill="none" stroke="currentColor" strokeWidth="1.8" aria-hidden>
    <path d={PATHS[kind]} />
  </svg>
)
