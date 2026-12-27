import { Button, Callout, Checkbox, List, ListItem, Section, Select, SidePanel, Stack, Text, type ComponentProps } from '@a-cloud/ui'
import type { PersonReport, Suggestion } from '@/app/engine/availability'
import { dayNumberOf, zoneTable } from '@/app/engine/time'
import { useEnv } from '@/app/state/env'
import { DURATIONS } from './findTime.ts'
import { Invite } from './Invite.tsx'
import type { FindTime as Found } from './useFindTime.ts'

type Props = { found: Found; onCreate: () => void; onClose: () => void }
type Marks = ComponentProps<'ListItem'>['trailing']

const HINDERED = { tentative: 'cal.ft.tentative', outside: 'cal.ft.outside' } as const

export function FindTime({ found, onCreate, onClose }: Props) {
  const { t, fmt, displayZone } = useEnv()
  const { wish, change, people, signals, suggestions, picked } = found
  const nameOf = (id: string) => (id === 'me' ? t('cal.ft.you') : (people.find((person) => person.id === id)?.name ?? ''))
  const hours = (minutes: number) => (minutes % 60 === 0 ? t('cal.ft.hours', { n: minutes / 60 }) : t('cal.ft.min', { n: minutes }))
  const hindrance = ({ personId, status }: PersonReport) => (found.isKnown(personId) && (status === 'tentative' || status === 'outside') ? [`${nameOf(personId)}: ${t(HINDERED[status])}`] : [])
  const unknown = people.filter(({ id }) => found.state === 'ready' && !found.isKnown(id))
  const about = ({ reports }: Suggestion) => [...reports.flatMap(hindrance), ...unknown.map(({ id }) => `${nameOf(id)}: ${t('cal.people.unknown')}`)]
  const marks = (suggestion: Suggestion): Marks => (people.length > 1 && about(suggestion).length === 0 ? [{ kind: 'chip', label: t('cal.ft.everyone'), signal: 'green' }] : [])
  return (
    <SidePanel label={t('cal.ft.title')} actions={[{ id: 'create', label: t('cal.ft.create'), primary: true, disabled: picked === null }]} onAction={onCreate} onClose={onClose}>
      <Stack gap={4}>
        <Invite guests={wish.guests} unclear={[]} onChange={(guests) => change({ guests })} />
        <Select label={t('cal.ft.duration')} value={String(wish.minutes)} options={DURATIONS.map((minutes) => ({ value: String(minutes), label: hours(minutes) }))} onChange={(value) => change({ minutes: Number(value) })} />
        <Checkbox label={t('cal.ft.relax')} checked={wish.isLate} onChange={(isLate) => change({ isLate })} />
        {people.length > 1 ? (
          <List label={t('cal.ft.people')}>
            {people.map(({ id }) => (
              <ListItem key={id} title={nameOf(id)} oneLine leading={[{ kind: 'icon', icon: 'user', label: nameOf(id).slice(0, 100), signal: signals.get(id) ?? 'gray' }]} trailing={unknown.some((person) => person.id === id) ? [{ kind: 'text', text: t('cal.people.unknown'), tone: 'muted' }] : []} />
            ))}
          </List>
        ) : null}
        {found.state === 'failed' ? (
          <Callout tone="danger" title={t('cal.ft.failed')}>
            <Button onPress={found.retry}>{t('cal.load.retry')}</Button>
          </Callout>
        ) : (
          <Section title={t('cal.ft.suggestions')}>
            {found.state === 'ready' && suggestions.length === 0 ? <Text tone="muted">{t('cal.ft.none')}</Text> : null}
            <List label={t('cal.ft.suggestions')}>
              {suggestions.map((suggestion) => {
                const day = dayNumberOf(zoneTable(displayZone).instantToLocal(suggestion.startMs))
                const told = about(suggestion).join(', ')
                return (
                  <ListItem
                    key={String(suggestion.startMs)}
                    title={`${fmt.dayMedium(day)} · ${fmt.time(suggestion.startMs)} – ${fmt.time(suggestion.endMs)}`}
                    {...(told ? { description: told.slice(0, 500) } : {})}
                    trailing={marks(suggestion)}
                    selected={picked === suggestion}
                    onPress={() => found.pick(suggestion)}
                  />
                )
              })}
            </List>
          </Section>
        )}
      </Stack>
    </SidePanel>
  )
}
