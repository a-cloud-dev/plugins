import { List, ListItem, SearchField, Stack, useEffect, useRef, useState, useT } from '@a-cloud/ui'
import { useAsk } from '../shared/act.ts'
import type { Party } from '../shared/types.ts'

type Props = { label: string; without: Party[]; persons?: boolean; onPick: (party: Party) => void }

export const same = (one: Party, other: Party): boolean => one.kind === other.kind && one.id === other.id

export function PeoplePicker({ label, without, persons = false, onPick }: Props) {
  const t = useT()
  const { ask, failed } = useAsk()
  const [query, setQuery] = useState('')
  const [found, setFound] = useState<Party[]>([])
  const asked = useRef('')
  useEffect(() => {
    asked.current = query
    if (query.trim() === '') return setFound([])
    const timer = setTimeout(async () => {
      const hits = await ask<Party[]>(`/find/people?q=${encodeURIComponent(query)}`, [])
      if (asked.current === query) setFound(hits)
    }, 150)
    return () => clearTimeout(timer)
  }, [query])
  const shown = found.filter((party) => !(persons && party.kind !== 'user') && !without.some((other) => same(party, other))).slice(0, 8)
  return (
    <Stack gap={2}>
      <SearchField label={label} placeholder={label} value={query} onChange={setQuery} />
      {query.trim() === '' ? null : (
        <List label={t('people.results')} empty={t(failed ? 'load.failed' : 'people.none')}>
          {shown.map((party) => (
            <ListItem
              key={`${party.kind}:${party.id}`}
              title={party.name}
              description={t(`people.${party.kind}`)}
              leading={[{ kind: 'avatar', name: party.name }]}
              onPress={() => {
                onPick(party)
                setQuery('')
              }}
            />
          ))}
        </List>
      )}
    </Stack>
  )
}
