import { useState } from 'react'
import { Button, IconButton } from '@/ui/Button'
import { SearchField } from '@/ui/kit/SearchField'
import { Checkbox, Switch } from '@/ui/Fields'
import { Properties, Property, RowButton, Select, StatusChip } from '@/ui/kit'
import { Dot } from '@/ui/kit/Dot'
import { cn } from '@/ui/cn'
import { useIsPhone } from '@/ui/hooks/useMediaQuery'
import { ResizablePane } from '@/ui/ResizablePane'
import type { Signal } from '@/ui/theme/signal'
import { isMe } from '../engine/identity'
import { useEnv } from '../state/env'
import type { Suggestion } from '../engine/availability'
import type { Person } from '../engine/model'
import { dayNumberOf, MS_DAY, zoneTable } from '../engine/time'
import { PERSON_SIGNALS } from './palette'
import { XIcon } from 'lucide-react'

type Props = {
  directory: readonly Person[]
  selected: readonly string[]
  duration: number
  relax: boolean
  suggestions: readonly Suggestion[]
  picked: number | null
  onSearch?: (query: string) => void
  onPeople: (ids: string[]) => void
  onDuration: (minutes: number) => void
  onRelax: (value: boolean) => void
  onPick: (index: number) => void
  onCreate: () => void
  onClose: () => void
}

const DURATIONS = [15, 30, 45, 60, 90, 120]

export function laneSignal(person: Person): Signal {
  return PERSON_SIGNALS[person.hue % PERSON_SIGNALS.length] ?? 'blue'
}

export function FindTimePanel(props: Props) {
  const { t, fmt, displayZone, now, myAddresses, busy } = useEnv()
  const isKnown = (id: string) => id === 'me' || busy.has(id)
  const isAllKnown = props.selected.every(isKnown)
  const narrow = useIsPhone()
  const [query, setQuery] = useState('')
  const shown = props.directory.filter((person) => !isMe(myAddresses, person.email) && (props.selected.includes(person.id) || `${person.name} ${person.email}`.toLowerCase().includes(query.trim().toLowerCase())))
  const byId = new Map(props.directory.map((person) => [person.id, person]))
  const organizerDay = (ms: number) => dayNumberOf(zoneTable(displayZone).instantToLocal(ms))
  const chosen = ['me', ...props.selected].map((id) => byId.get(id)).filter((person): person is Person => person !== undefined)
  const toggle = (id: string, on: boolean) => props.onPeople(on ? [...props.selected, id] : props.selected.filter((other) => other !== id))
  return (
    <ResizablePane storageKey="calendar-findtime" side="right" defaultWidth={384} minWidth={280} maxWidth={560} disabled={narrow} aria-label={t('cal.ft.title')} className="h-full w-full border-l border-border bg-background md:w-96">
      <div className="flex h-toolbar shrink-0 items-center border-b border-border pr-2 pl-4">
        <h2 className="flex-1 text-base font-semibold">{t('cal.ft.title')}</h2>
        <IconButton small icon={XIcon} label={t('cal.close')} onClick={props.onClose} />
      </div>
      <div className="scroll-thin flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-4">
        <section aria-label={t('cal.ft.people')} className="flex flex-col">
          <h3 className="mb-1 text-xs font-medium text-muted-foreground">{t('cal.ft.people')}</h3>
          <SearchField label={t('cal.ft.search')} placeholder={t('cal.ft.search')} value={query} onChange={(text) => { setQuery(text); props.onSearch?.(text) }} onClear={() => setQuery('')} />
          <div className="scroll-thin mt-1 max-h-40 overflow-y-auto">
            {shown.length === 0 && query.trim() !== '' ? <p className="py-2 text-sm text-muted-foreground">{t('cal.ft.noPeople')}</p> : null}
            {shown
              .map((person) => (
                <Checkbox key={person.id} className="w-full" label={person.name} checked={props.selected.includes(person.id)} onChange={(event) => toggle(person.id, event.target.checked)} />
              ))}
          </div>
        </section>
        <Properties>
          <Property label={t('cal.ft.duration')}>
            <Select
              property
              label={t('cal.ft.duration')}
              value={String(props.duration)}
              options={DURATIONS.map((minutes) => ({ value: String(minutes), label: minutes >= 60 && minutes % 60 === 0 ? t('cal.ft.hours', { n: minutes / 60 }) : t('cal.ft.min', { n: minutes }) }))}
              onChange={(value) => props.onDuration(Number(value))}
            />
          </Property>
          <Property label={t('cal.ft.relax')}>
            <Switch label={t('cal.ft.relax')} checked={props.relax} onChange={props.onRelax} />
          </Property>
        </Properties>
        <div className="flex flex-col">
          {chosen.map((person) => (
            <div key={person.id} className="flex h-dense items-center gap-2 text-sm">
              <Dot signal={laneSignal(person)} />
              <span className="min-w-0 flex-1 truncate">{person.id === 'me' ? t('cal.ft.you') : person.name}</span>
              {isKnown(person.id) ? null : <span className="text-xs text-muted-foreground">{t('cal.people.unknown')}</span>}
              <span className="text-xs text-muted-foreground">
                {fmt.timeIn(now, person.timeZone)} {fmt.zoneName(person.timeZone, now)}
              </span>
            </div>
          ))}
          <p className="text-xs text-subtle">{t('cal.ft.lanes')}</p>
        </div>
        <section aria-label={t('cal.ft.suggestions')} className="flex flex-col gap-1">
          <h3 className="text-xs font-medium text-muted-foreground">{t('cal.ft.suggestions')}</h3>
          {props.suggestions.length === 0 ? <p className="py-2 text-sm text-muted-foreground">{t('cal.ft.none')}</p> : null}
          {props.suggestions.map((suggestion, index) => {
            const day = organizerDay(suggestion.startMs)
            return (
              <RowButton key={suggestion.startMs} onClick={() => props.onPick(index)} aria-pressed={props.picked === index} className={cn('h-auto flex-col items-stretch gap-1 border border-border py-2', props.picked === index && 'border-primary bg-selected')}>
                <span className="flex items-center gap-2">
                  <span className="flex-1 text-sm font-medium">
                    {fmt.dayMedium(day)} · {fmt.time(suggestion.startMs)} – {fmt.time(suggestion.endMs)}
                  </span>
                  {suggestion.everyoneFree && isAllKnown ? <StatusChip tone="success" outlined label={t('cal.ft.everyone')} /> : null}
                </span>
                <span className="flex flex-wrap gap-1">
                  {suggestion.reports.map((report) => {
                    const person = byId.get(report.personId)
                    if (!person) return null
                    const shift = report.localDay - day
                    const minuteMs = Date.UTC(2024, 0, 1, 0, Math.round(report.localMinute))
                    const label = `${person.id === 'me' ? t('cal.ft.you') : person.name.split(' ')[0]} ${fmt.timeIn(minuteMs, 'UTC')}${shift ? (shift > 0 ? ' +1' : ' −1') : ''}`
                    const title = `${t('cal.ft.timeIn', { time: fmt.timeIn(suggestion.startMs, person.timeZone), zone: fmt.zoneName(person.timeZone, suggestion.startMs) })}${!isKnown(report.personId) ? `, ${t('cal.people.unknown')}` : report.status === 'outside' ? `, ${t('cal.ft.outside')}` : report.status === 'tentative' ? `, ${t('cal.ft.tentative')}` : ''}`
                    return <StatusChip key={report.personId} label={label} title={title} tone={report.status === 'free' && isKnown(report.personId) ? 'neutral' : 'warning'} outlined={report.status === 'free' && isKnown(report.personId)} />
                  })}
                </span>
              </RowButton>
            )
          })}
        </section>
      </div>
      <div className="shrink-0 border-t border-border p-3">
        <Button block variant="filled" disabled={props.picked === null} onClick={props.onCreate}>
          {t('cal.ft.create')}
        </Button>
      </div>
    </ResizablePane>
  )
}

export const FIND_WINDOW_MS = 14 * MS_DAY
