import { Button, Form, Properties, Property, Row, Select, Stack, Text, TextField } from '@a-cloud/ui'
import type { CalendarInfo } from '@/app/engine/model'
import { formatLocalDate } from '@/app/engine/time'
import type { QuickParse } from '@/app/nlp/parse'
import type { Guest } from '@/app/state/editorDraft'
import { useEnv, type CalendarEnv } from '@/app/state/env'
import { ruleText } from '@/app/state/repeatText'
import { spanOfInterval } from '@/ui/schedule/items'
import type { ViewState } from '@/app/state/viewState'
import type { Interval } from '@/ui/schedule/machine'
import type { Signal } from '@/ui/theme/signal'

type Props = {
  quick: NonNullable<ViewState['quick']>
  calendars: readonly CalendarInfo[]
  signals: ReadonlyMap<string, Signal>
  parsed: QuickParse | null
  guests: readonly Guest[]
  unclear: readonly string[]
  interval: Interval
  onTitle: (title: string) => void
  onCalendar: (id: string) => void
  onSave: () => void
  onMore: () => void
}

const LONGEST_TITLE = 500
const MINUTES_A_DAY = 1440

function whenText(interval: Interval, { fmt, displayZone }: CalendarEnv): string {
  const { start, end, allDay } = spanOfInterval(interval, displayZone)
  const dayOf = (minute: number) => Math.floor(minute / MINUTES_A_DAY)
  return fmt.dateTimeRange(Date.parse(start), Date.parse(end), allDay, dayOf(interval.start), dayOf(interval.end - 1) + 1)
}

export function Quick({ quick, calendars, signals, parsed, guests, unclear, interval, onTitle, onCalendar, onSave, onMore }: Props) {
  const env = useEnv()
  const { t, fmt, locale } = env
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  return (
    <Form label={t('cal.create')} onSubmit={onSave}>
      <Stack gap={3}>
        <TextField variant="line" autoFocus label={t('cal.add.title')} placeholder={t('cal.add.title')} value={quick.title} maxLength={LONGEST_TITLE} onChange={onTitle} />
        <Text>{whenText(interval, env)}</Text>
        <Properties>
          {parsed?.recurrence ? <Property label={t('cal.repeat')}><Text>{ruleText(parsed.recurrence, formatLocalDate(Math.floor(interval.start / 1440)), { t, fmt, locale })}</Text></Property> : null}
          {parsed?.location ? <Property label={t('cal.location')}><Text>{parsed.location}</Text></Property> : null}
          {guests.length > 0 ? <Property label={t('cal.guests')}><Text>{guests.map((guest) => guest.name || guest.email).join(', ')}</Text></Property> : null}
          {unclear.map((name) => <Property key={name} label={name}><Text tone="muted">{t('cal.guests.several')}</Text></Property>)}
          <Property label={t('cal.calendar')}>
            <Select compact label={t('cal.calendar')} value={quick.calendarId} options={writable.map(({ id, name }) => ({ value: id, label: name, signal: signals.get(id) ?? 'blue' }))} onChange={onCalendar} />
          </Property>
        </Properties>
        <Row align="end" gap={2}>
          <Button variant="text" onPress={onMore}>{t('cal.moreOptions')}</Button>
          <Button variant="filled" type="submit">{t('cal.save')}</Button>
        </Row>
      </Stack>
    </Form>
  )
}
