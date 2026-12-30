import { useAct, useEffect, useState, useVisit } from '@a-cloud/ui'
import { get, type Shelf, type Wanted } from '../generated.ts'
import { queryOf } from './wanted.ts'

const PAUSE = 4000
const FRESH = ['rows', 'total', 'state', 'checking', 'folders', 'senders', 'kinds', 'tags', 'fields', 'rules', 'filing', 'desk']

export type Browsing = ReturnType<typeof useShelf>

export function useShelf({ wanted, state, checking }: Shelf) {
  const visit = useVisit()
  const act = useAct()
  const [chosen, setChosen] = useState<string[]>([])
  const [open, setOpen] = useState<number | null>(wanted.one)
  const isBusy = state.waiting > 0 || state.looking || state.ordering || checking

  const show = (next: Wanted) => {
    setChosen([])
    void visit('get', get('/'), queryOf(next))
  }
  const narrow = (changes: Partial<Wanted>) => show({ ...wanted, part: null, one: null, ...changes })
  const seek = (words: string) => void visit('get', get('/'), queryOf({ ...wanted, words, part: null, one: null }), { background: true })

  useEffect(() => {
    if (!isBusy) return
    const timer = setInterval(() => void visit('get', get('/'), queryOf(wanted), { only: FRESH, background: true }), PAUSE)
    return () => clearInterval(timer)
  }, [isBusy, JSON.stringify(wanted)])

  return { act, chosen, setChosen, open, setOpen, show, narrow, seek, isBusy }
}
