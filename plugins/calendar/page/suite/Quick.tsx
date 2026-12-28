import { Button, Form, Row, Select, Stack, TextField } from '@a-cloud/ui'
import type { CalendarInfo } from '@/engine/model'
import { formatLocalDate } from '@/engine/time'
import type { Guest } from '@/state/editorDraft'
import { useEnv } from '@/state/env'
import { REPEAT_CHOICES } from '@/state/repeat'
import { ruleText } from '@/state/repeatText'
import type { QuickOwn, ViewState } from '@/state/viewState'
import type { Signal } from '@/theme/signal'
import { writableCalendar } from '@/views/pageActions'
import { Invite } from './Invite.tsx'
import type { QuickFacts } from './useQuick.ts'
import { When } from './When.tsx'

type Draft = NonNullable<ViewState['quick']>
type Props = {
  quick: Draft
  facts: QuickFacts
  calendars: readonly CalendarInfo[]
  signals: ReadonlyMap<string, Signal>
  guests: readonly Guest[]
  unclear: readonly string[]
  onChange: (change: Partial<Draft>) => void
  onSave: () => void
  onMore: () => void
}

const LONGEST_TITLE = 500

export function Quick({ quick, facts, calendars, signals, guests, unclear, onChange, onSave, onMore }: Props) {
  const env = useEnv()
  const { t, fmt, locale } = env
  const { interval, location, rule, repeat } = facts
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  const choices = REPEAT_CHOICES.filter((choice) => choice !== 'custom' || repeat === 'custom')
  const repeatLabel = (choice: (typeof choices)[number]) => (choice === 'custom' && rule ? ruleText(rule, formatLocalDate(Math.floor(interval.start / 1440)), { t, fmt, locale }) : t(`cal.repeat.${choice}`))
  const own = (change: QuickOwn) => onChange({ own: { ...quick.own, ...change } })
  const invite = (next: Guest[]) => {
    const left = guests.filter(({ email }) => !next.some((guest) => guest.email === email)).map(({ email }) => email.toLowerCase())
    const without = [...(quick.own?.without ?? []), ...left].filter((email) => !next.some((guest) => guest.email.toLowerCase() === email))
    onChange({ extraGuests: next, own: { ...quick.own, without } })
  }
  return (
    <Form label={t('cal.create')} onSubmit={onSave}>
      <Stack gap={3}>
        <TextField variant="line" autoFocus label={t('cal.add.title')} placeholder={t('cal.add.title')} value={quick.title} maxLength={LONGEST_TITLE} onChange={(title) => onChange({ title })} />
        <When interval={interval} minutes={quick.minutes} onChange={(next) => own({ interval: next })} />
        {repeat !== 'none' || quick.own?.repeat !== undefined ? <Select label={t('cal.repeat')} value={repeat} options={choices.map((choice) => ({ value: choice, label: repeatLabel(choice) }))} onChange={(chosen) => own({ repeat: choices.find((choice) => choice === chosen) })} /> : null}
        <Invite guests={guests} unclear={unclear} onChange={invite} />
        {location !== '' || quick.own?.location !== undefined ? <TextField label={t('cal.location')} value={location} maxLength={LONGEST_TITLE} onChange={(next) => own({ location: next })} /> : null}
        {quick.calendarId !== writableCalendar(env) ? <Select label={t('cal.calendar')} value={quick.calendarId} options={writable.map(({ id, name }) => ({ value: id, label: name, signal: signals.get(id) ?? 'blue' }))} onChange={(calendarId) => onChange({ calendarId })} /> : null}
        <Row align="end" gap={2}>
          <Button variant="text" onPress={onMore}>{t('cal.moreOptions')}</Button>
          <Button variant="filled" type="submit">{t('cal.save')}</Button>
        </Row>
      </Stack>
    </Form>
  )
}
