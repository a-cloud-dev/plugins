import { useEffect, useState } from '@a-cloud/ui'
import { post, type Row, type Shelf } from '../generated.ts'
import type { Browsing } from './useShelf.ts'

export type Undo = { what: 'confirmed' | 'aside'; ids: number[]; at: number }
export type Queue = ReturnType<typeof useQueue>

export function useQueue({ rows, wanted }: Shelf, { act, chosen, setChosen, open, setOpen }: Browsing) {
  const [undo, setUndo] = useState<Undo | null>(null)
  const at = rows.findIndex(({ id }) => id === open)
  const isLeaving = wanted.show === 'open'

  const after = (ids: number[]): Row | undefined => {
    const stays = (row: Row) => !ids.includes(row.id)
    return rows.slice(at + 1).find(stays) ?? rows.slice(0, Math.max(0, at)).findLast(stays)
  }
  const meant = (): number[] => (chosen.length > 0 ? chosen.map(Number) : at < 0 ? [] : [rows[at]?.id ?? 0])
  const leave = async (what: Undo['what'], ids: number[]) => {
    if (ids.length === 0) return
    const isGoing = isLeaving && open !== null && ids.includes(open)
    if (isGoing) setOpen(after(ids)?.id ?? null)
    const done = what === 'confirmed' ? act.run('post', post('/confirmed'), { ids }) : act.run('post', post('/aside'), { ids, on: true })
    if (await done) {
      setUndo({ what, ids, at: Date.now() })
      setChosen([])
    } else if (isGoing) {
      setOpen(open)
    }
  }
  const confirm = (ids = meant()) => leave('confirmed', ids)
  const setAside = (ids = meant()) => leave('aside', ids)
  const takeBack = async () => {
    if (!undo) return
    const { what, ids } = undo
    setUndo(null)
    const done = what === 'confirmed' ? act.run('post', post('/reopened'), { ids }) : act.run('post', post('/aside'), { ids, on: false })
    if ((await done) && open !== null) setOpen(ids[0] ?? null)
  }
  const step = (way: number) => {
    const next = rows[Math.min(rows.length - 1, Math.max(0, at + way))]
    if (next) setOpen(next.id)
  }
  useEffect(() => setUndo(null), [wanted.show])

  return { undo, setUndo, confirm, setAside, takeBack, step, next: at < 0 ? undefined : rows[at + 1] }
}
