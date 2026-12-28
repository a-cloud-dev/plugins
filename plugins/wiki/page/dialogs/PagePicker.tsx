import { List, ListItem, SearchField, Stack, useEffect, useRef, useState, useT } from '@a-cloud/ui'
import { useAsk } from '../shared/act.ts'
import { wordsOf } from '../shared/format.ts'
import type { FoundPage } from '../shared/types.ts'

type Props = { label: string; near?: number; moving?: number | null; selected?: number | null; onPick: (page: FoundPage) => void }

export function PagePicker({ label, near, moving, selected, onPick }: Props) {
  const t = useT()
  const { ask, failed } = useAsk()
  const [query, setQuery] = useState('')
  const [found, setFound] = useState<FoundPage[]>([])
  const [answered, setAnswered] = useState<string | null>(null)
  const asked = useRef('')
  useEffect(() => {
    asked.current = query
    const timer = setTimeout(async () => {
      const asks = `q=${encodeURIComponent(query)}${near === undefined ? '' : `&near=${near}`}`
      const hits = await ask<FoundPage[]>(moving === undefined ? `/find/pages?${asks}` : `/find/places?${asks}${moving === null ? '' : `&moving=${moving}`}`, [])
      if (asked.current !== query) return
      setFound(hits)
      setAnswered(query)
    }, 150)
    return () => clearTimeout(timer)
  }, [query, near])
  const first = () => {
    if (query.trim() !== '' && answered === query && found[0] && found[0].id !== selected) onPick(found[0])
  }
  return (
    <Stack gap={2}>
      <SearchField label={label} placeholder={label} wide value={query} onChange={setQuery} onSubmit={first} />
      <List label={t('move.results')} empty={t(failed ? 'load.failed' : answered === null ? 'loading' : 'search.empty')}>
        {found.slice(0, query.trim() === '' ? 4 : 8).map((page) => (
          <ListItem key={page.id} title={page.title || t('untitled')} description={[page.space, page.above].filter(Boolean).join(' · ')} marked={wordsOf(query)} selected={page.id === selected} onPress={() => onPick(page)} />
        ))}
      </List>
    </Stack>
  )
}
