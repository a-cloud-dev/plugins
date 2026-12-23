import { List, ListItem, Row, SearchField, Stack, Text, ToggleChip, useEffect, useRef, useState, useT } from '@a-cloud/ui'
import { post, type PersonLine } from '../generated.ts'
import type { Act } from './act.ts'
import { statusText } from './status.ts'

export type Chosen = { id: string; name: string }
type Props = { label: string; chosen: Chosen[]; onChange: (people: Chosen[]) => void; act: Act; without?: string[]; autoFocus?: boolean; most?: number }

const WAIT_MS = 200

export function usePeople(act: Act, typed: string): { found: PersonLine[]; busy: boolean } {
  const [found, setFound] = useState<{ typed: string; people: PersonLine[] }>({ typed: '', people: [] })
  const latest = useRef('')
  latest.current = typed.trim()
  useEffect(() => {
    if (latest.current === '') return
    const timer = setTimeout(() => {
      const asked = latest.current
      void act.ask<PersonLine[]>(post('/find-people'), { text: asked }).then(({ value }) => {
        if (asked === latest.current) setFound({ typed: asked, people: value ?? [] })
      })
    }, WAIT_MS)
    return () => clearTimeout(timer)
  }, [typed])
  return latest.current === '' ? { found: [], busy: false } : { found: found.people, busy: found.typed !== latest.current }
}

export function PeoplePicker({ label, chosen, onChange, act, without = [], autoFocus, most = 5 }: Props) {
  const t = useT()
  const [typed, setTyped] = useState('')
  const { found, busy } = usePeople(act, typed)
  const taken = [...without, ...chosen.map((person) => person.id)]
  const offered = found.filter((person) => !taken.includes(person.id)).slice(0, most)
  const add = (person: PersonLine | undefined) => {
    if (!person) return
    onChange([...chosen, { id: person.id, name: person.name }])
    setTyped('')
  }
  return (
    <Stack gap={2}>
      {chosen.length > 0 ? (
        <Row gap={1} wrap>
          {chosen.map((person) => <ToggleChip key={person.id} label={`${person.name} ×`} pressed onChange={() => onChange(chosen.filter((one) => one.id !== person.id))} />)}
        </Row>
      ) : null}
      <SearchField label={label} placeholder={label} value={typed} onChange={setTyped} onSubmit={() => add(offered[0])} autoFocus={autoFocus} wide />
      {offered.length > 0 ? (
        <List label={t('people.found')}>
          {offered.map((person) => <ListItem key={person.id} title={person.name} description={statusText(person.status) || undefined} leading={[{ kind: 'avatar', name: person.name }]} onPress={() => add(person)} />)}
        </List>
      ) : null}
      {typed.trim() !== '' && !busy && offered.length === 0 ? <Text tone="muted" size="small">{t('people.nobody')}</Text> : null}
    </Stack>
  )
}
