import { List, ListItem, SearchField, Stack, useEffect, useRef, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'

export type Party = { kind: 'user' | 'group'; id: string; name: string }

export function PeoplePicker({ act, without, onPick }: { act: Act; without: string[]; onPick: (party: Party) => void }) {
  const t = useT()
  const [query, setQuery] = useState('')
  const [found, setFound] = useState<Party[] | null>(null)
  const asked = useRef('')
  useEffect(() => {
    asked.current = query
    if (query.trim() === '') return setFound(null)
    const timer = setTimeout(async () => {
      const hits = await act.ask<Party[]>(`/parties?q=${encodeURIComponent(query)}`, [])
      if (asked.current === query) setFound(hits)
    }, 150)
    return () => clearTimeout(timer)
  }, [query])
  const pick = (party: Party) => {
    onPick(party)
    setQuery('')
  }
  return (
    <Stack gap={2}>
      <SearchField autoFocus label={t('share.find')} placeholder={t('share.find')} value={query} onChange={setQuery} />
      {found === null ? null : (
        <List label={t('share.found')} empty={t('share.nobody')}>
          {found
            .filter((party) => !without.includes(`${party.kind}:${party.id}`))
            .map((party) => (
              <ListItem key={`${party.kind}:${party.id}`} title={party.name} description={t(`party.${party.kind}`)} leading={[{ kind: 'avatar', name: party.name.slice(0, 100) }]} onPress={() => pick(party)} />
            ))}
        </List>
      )}
    </Stack>
  )
}
