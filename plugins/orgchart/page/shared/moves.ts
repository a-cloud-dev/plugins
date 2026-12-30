import { useFormat, useT } from '@a-cloud/ui'
import { isBelow, type Chart } from './chart.ts'
import type { Deeds } from './deeds.tsx'

export type Moves = { move: (seat: number, lead: number, day?: string) => Promise<boolean>; second: (seat: number, lead: number) => Promise<boolean> }

export function useMoves(deeds: Deeds, chart: Chart): Moves {
  const t = useT()
  const { fill } = useFormat()
  const second: Moves['second'] = async (id, lead) => {
    const [seat, other] = [chart.byId.get(id), chart.byId.get(lead)]
    if (!seat || !other) return false
    return deeds.change(id, { second: lead }, fill('second.done', { name: seat.label, lead: other.label }))
  }
  const move: Moves['move'] = async (id, lead, day = '') => {
    const seat = chart.byId.get(id)
    const other = chart.byId.get(lead)
    if (!seat || (lead !== 0 && (!other || isBelow(other, seat)))) return false
    const before = seat.lead?.id ?? 0
    const message = other ? fill('move.done', { name: seat.label, lead: other.label }) : fill('move.top.done', { name: seat.label })
    const run = async () => {
      await deeds.change(id, { lead: before, second: lead }, fill('second.done', { name: seat.label, lead: other?.label ?? '' }))
    }
    const offer = other && before !== 0 ? { label: t('move.second'), run } : undefined
    return deeds.change(id, { lead }, message, { day, offer })
  }
  return { move, second }
}
