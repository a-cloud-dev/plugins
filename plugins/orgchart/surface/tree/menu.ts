import type { Seat } from '../../page/shared/chart.ts'
import { mayAdd, mayMove, type Given } from './kinds.ts'

type Item = { id: string; label: string; keys?: string }

export function itemsFor(given: Given, seat: Seat): Item[] {
  const label = (key: string) => given.texts[key] ?? key
  return [
    { id: 'open', label: label('card'), keys: 'enter' },
    { id: 'around', label: label('around') },
    ...(mayMove(given, seat) ? [{ id: 'edit', label: label('edit'), keys: 'e' }, { id: 'moveTo', label: label('moveTo.menu'), keys: 'm' }] : []),
    ...(mayAdd(given) ? [{ id: 'add', label: label('add'), keys: 'n' }] : []),
    ...(seat.team.length > 0 ? [{ id: 'export', label: label('export') }] : []),
  ]
}
