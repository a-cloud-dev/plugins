import { Hotkey, SearchField, useEffect, useRef, useState, useT, useVisit } from '@a-cloud/ui'
import { listPath } from '../shared/paths.ts'
import type { Query } from '../shared/types.ts'

const TYPING = 120

function useSearch(query: Query) {
  const visit = useVisit()
  const [typed, type] = useState(query.q)
  const sent = useRef(query.q)
  useEffect(() => {
    if (typed === sent.current) return
    const timer = setTimeout(() => {
      sent.current = typed
      void visit('get', listPath({ ...query, q: typed, page: 0 }), undefined, { background: true })
    }, TYPING)
    return () => clearTimeout(timer)
  }, [typed])
  useEffect(() => {
    if (query.q !== sent.current) {
      sent.current = query.q
      type(query.q)
    }
  }, [query.q])
  return { typed, type }
}

export function Search({ query }: { query: Query }) {
  const t = useT()
  const { typed, type } = useSearch(query)
  const [asked, ask] = useState(0)
  return (
    <>
      <SearchField key={asked} autoFocus={asked > 0} label={t('search')} placeholder={t('search')} value={typed} onChange={type} />
      <Hotkey keys="/" label={t('search')} onPress={() => ask(asked + 1)} />
    </>
  )
}
