import { useAct, useEffect, useMemo, useState } from '@a-cloud/ui'
import { chartOf, joined, type Chart, type Columns } from './chart.ts'

export type Whole = { chart: Chart; text: string; isReady: boolean; share: number }

export function useWhole(id: number, columns: Columns): Whole {
  const act = useAct()
  const start = useMemo(() => JSON.stringify(columns), [columns])
  const isWhole = columns.ids.length >= columns.total
  const [held, hold] = useState({ start: '', text: '' })
  const [count, setCount] = useState(0)
  useEffect(() => {
    if (isWhole) return
    let isWanted = true
    const gather = async () => {
      let all = columns
      while (all.ids.length < all.total) {
        const next = await act.ask<Columns>('get', `/c/${id}/columns?from=${all.ids.length}`)
        if (!isWanted || !next || next.stamp !== all.stamp || next.ids.length === 0) return
        all = joined(all, next)
        setCount(all.ids.length)
      }
      hold({ start, text: JSON.stringify(all) })
    }
    void gather()
    return () => {
      isWanted = false
    }
  }, [id, start])
  const text = isWhole ? start : held.text
  const chart = useMemo(() => chartOf(text === '' ? { ...columns, ids: [] } : JSON.parse(text)), [text])
  return { chart, text, isReady: text !== '', share: Math.min(1, Math.max(count, columns.ids.length) / Math.max(1, columns.total)) }
}
