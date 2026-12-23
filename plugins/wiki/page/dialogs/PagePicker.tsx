import { List, ListItem, SearchField, Stack, useEffect, useRef, useState, useT } from '@a-cloud/ui'
import { useAsk } from '../shared/act.ts'
import { wordsOf } from '../shared/format.ts'
import type { FoundPage } from '../shared/types.ts'

type Props = { label: string; near?: number; without?: number; selected?: number | null; onPick: (page: FoundPage) => void }

export function PagePicker({ label, near, without, selected, onPick }: Props) {
  const t = useT()
  const { ask, failed } = useAsk()
  const [query, setQuery] = useState('')
  const [found, setFound] = useState<FoundPage[]>([])
  const asked = useRef('')
  useEffect(() => {
    asked.current = query
    const timer = setTimeout(async () => {
      const hits = await ask<FoundPage[]>(`/find/pages?q=${encodeURIComponent(query)}&near=${near ?? ''}`, [])
      if (asked.current === query) setFound(hits)
    }, 150)
    return () => clearTimeout(timer)
  }, [query, near])
  return (
    <Stack gap={2}>
      <SearchField label={label} placeholder={label} value={query} onChange={setQuery} autoFocus />
      <List label={t('move.results')} empty={t(failed ? 'load.failed' : 'search.empty')}>
        {found
          .filter((page) => page.id !== without)
          .slice(0, 8)
          .map((page) => (
            <ListItem key={page.id} title={page.title || t('untitled')} description={page.space} marked={wordsOf(query)} selected={page.id === selected} onPress={() => onPick(page)} />
          ))}
      </List>
    </Stack>
  )
}
