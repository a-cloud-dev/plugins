import { useCall, useEffect, useRef, useState } from '@a-cloud/ui'
import { get, type Recent } from '../generated.ts'

const STEP = 100

type Found = { recent: readonly Recent[]; more: boolean }
type Given = { kind: string | null; recent: readonly Recent[]; more: boolean }

export function useRecent({ kind, recent, more }: Given) {
  const call = useCall()
  const [words, setWords] = useState('')
  const [limit, setLimit] = useState(STEP)
  const [found, setFound] = useState<Found | null>(null)
  const turn = useRef(0)
  const wanted = words.trim()
  useEffect(() => {
    const own = ++turn.current
    if (!wanted && limit === STEP) return setFound(null)
    void call('get', get('/recent'), { kind: kind ?? '', words: wanted, limit }).then(({ data }) => own === turn.current && data && setFound(data as unknown as Found))
  }, [wanted, limit, kind, recent])
  const search = (text: string) => {
    setWords(text)
    setLimit(STEP)
  }
  return { words, search, shown: found ?? { recent, more }, onMore: () => setLimit((held) => held + STEP) }
}
