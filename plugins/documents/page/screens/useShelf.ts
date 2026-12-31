import { useAct, useEffect, useState, useVisit } from '@a-cloud/ui'
import { get, post, type Shelf, type Wanted } from '../generated.ts'
import { usePlaceBefore, useTold } from './useGiving.ts'
import { queryOf } from './wanted.ts'

const PAUSE = 4000
const FRESH = ['rows', 'total', 'state', 'checking', 'full', 'outdated', 'reach', 'folders', 'senders', 'kinds', 'tags', 'fields', 'rules', 'filing', 'desk', 'archive']

export type Undo = { what: 'confirmed' | 'aside' | 'changed' | 'away'; ids: number[]; at: number; past?: number }
export type Browsing = ReturnType<typeof useShelf>

export function useShelf({ wanted, state, checking }: Shelf) {
  const visit = useVisit()
  const act = useAct()
  const [chosen, setChosen] = useState<string[]>([])
  const [open, setOpen] = useState<number | null>(wanted.one)
  const [isPrinting, setPrinting] = useState(false)
  const [undo, setUndo] = useState<Undo | null>(null)
  const { leaveFrom } = usePlaceBefore()
  const [told, setTold] = useTold()
  const isBusy = state.waiting > 0 || state.looking || state.ordering || checking

  const show = (next: Wanted) => {
    setChosen([])
    void visit('get', get('/'), queryOf(next))
  }
  const narrow = (changes: Partial<Wanted>) => show({ ...wanted, part: null, one: null, ...changes })
  const seek = (words: string) => void visit('get', get('/'), queryOf({ ...wanted, words, part: null, one: null }), { background: true })

  const refresh = () => void visit('get', get('/'), queryOf(wanted), { background: true })

  const change = async (path: '/fields' | '/tags' | '/values' | '/notes' | '/deadlines', ids: number[], more: Record<string, unknown>): Promise<boolean> => {
    if (ids.length < 2) return act.run('post', post(path), { ids, ...more })
    const past = await act.ask<number>('post', post(path), { ids, ...more })
    if (past === undefined) return false
    setUndo({ what: 'changed', ids, at: Date.now(), past })
    await visit('get', get('/'), queryOf(wanted), { only: FRESH, background: true })
    return true
  }

  const bind = (ids: number[]) => {
    leaveFrom(wanted)
    void visit('get', get('/pages'), { ids: ids.join(',') })
  }
  useEffect(() => {
    if (told === '') return
    act.say(told)
    setTold('')
  }, [told])

  useEffect(() => {
    if (!isBusy) return
    const timer = setInterval(() => void visit('get', get('/'), queryOf(wanted), { only: FRESH, background: true }), PAUSE)
    return () => clearInterval(timer)
  }, [isBusy, JSON.stringify(wanted)])

  return { undo, setUndo, change, act, chosen, setChosen, open, setOpen, show, narrow, seek, bind, refresh, isBusy, isPrinting, setPrinting }
}
