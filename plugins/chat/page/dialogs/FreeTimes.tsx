import { Button, Row, Stack, Text, useEffect, useLocale, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Act } from '../shared/act.ts'
import { isoAt, timeOf } from '../shared/clock.ts'
import { clashesOf, offeredOf, withMissing, type Clash, type FreeLine, type Slot } from '../shared/free.ts'
import type { Chosen } from '../shared/PeoplePicker.tsx'

const HOURS = 28
const TELLS = [['busy', 'free.busy'], ['maybe', 'free.maybe'], ['unknown', 'free.unknown']] as const

type Props = { people: Chosen[]; day: string; slot: Slot; own: Slot | null; act: Act; onTake: (time: string) => void }

function useLines(people: Chosen[], day: string, act: Act): FreeLine[] | null {
  const [lines, setLines] = useState<{ key: string; found: FreeLine[] | null }>({ key: '', found: null })
  const ids = people.map((person) => person.id).sort()
  const key = [day, ...ids].join(' ')
  useEffect(() => {
    let isWanted = true
    const start = isoAt(day, 0, 0)
    const end = new Date(Date.parse(start) + HOURS * 3_600_000).toISOString()
    void act.ask<FreeLine[] | null>(post('/meetings/free'), { people: ids, start, end }).then(({ value }) => {
      if (isWanted) setLines({ key, found: value ? withMissing(value, ids) : null })
    })
    return () => {
      isWanted = false
    }
  }, [key])
  return lines.key === key ? lines.found : null
}

export function FreeTimes({ people, day, slot, own, act, onTake }: Props) {
  const t = useT()
  const locale = useLocale()
  const lines = useLines(people, day, act)
  if (lines === null) return null
  const clashes = clashesOf(lines, slot, own)
  const namesOf = (state: Clash['state']) => clashes.filter((clash) => clash.state === state).map((clash) => people.find((person) => person.id === clash.person)?.name ?? t('you')).join(', ')
  const isTaken = clashes.some((clash) => clash.state !== 'unknown')
  const offered = isTaken ? offeredOf(lines, day, slot, own) : []
  const take = (start: number) => onTake(new Date(start).toTimeString().slice(0, 5))
  return (
    <Stack gap={1}>
      {clashes.length === 0 && people.length > 0 ? <Text tone="muted">{t('free.all')}</Text> : null}
      {TELLS.map(([state, text]) => (namesOf(state) === '' || (state === 'unknown' && people.length === 0) ? null : <Text key={state} tone={state === 'busy' ? 'danger' : 'muted'}>{t(text).replace('{names}', namesOf(state))}</Text>))}
      {offered.length === 0 ? null : (
        <Row gap={2} wrap>
          <Text tone="muted">{t('free.others')}</Text>
          {offered.map((start) => <Button key={start} onPress={() => take(start)}>{timeOf(new Date(start).toISOString(), locale)}</Button>)}
        </Row>
      )}
    </Stack>
  )
}
