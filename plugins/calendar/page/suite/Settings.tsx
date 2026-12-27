import { Button, IconButton, Row, Section, Select, SidePanel, Stack, Switch, Text, TextField } from '@a-cloud/ui'
import type { CalendarSettings } from '@/host/api'
import { useEnv } from '@/app/state/env'
import { VIEW_ORDER } from '@/app/state/range'
import { reminderText, usualMinutes } from '@/app/state/reminders'
import { zoneOptions } from '@/app/state/zones'
import { WorkHours } from './WorkHours.tsx'

type Change = (change: Partial<CalendarSettings>) => void
type Props = { onChange: Change; onExport: () => void; onClose: () => void }
type Choice = { label: string; value: string; options: ReadonlyArray<{ value: string; label: string }>; onChange: (value: string) => void }

const REMINDERS = [null, 0, 5, 10, 15, 30, 60, 1440]
const LENGTHS = [10, 15, 20, 30, 45, 60, 90, 120, 180]
const WEEK_STARTS = [1, 6, 7]
const CLOCKS = ['auto', '12', '24'] as const
const MOST_CLOCKS = 10
const LONGEST_NOTE = 500

const Choices = ({ choices }: { choices: readonly Choice[] }) => <>{choices.map(({ label, value, options, onChange }) => <Select key={label} label={label} value={value} options={[...options]} onChange={onChange} />)}</>

function Looks({ onChange }: { onChange: Change }) {
  const { t, fmt, prefs } = useEnv()
  const choices: Choice[] = [
    { label: t('cal.settings.defaultView'), value: prefs.defaultView, options: VIEW_ORDER.map((view) => ({ value: view, label: t(`cal.view.${view}`) })), onChange: (chosen) => onChange({ defaultView: VIEW_ORDER.find((view) => view === chosen) ?? 'week' }) },
    { label: t('cal.settings.weekStart'), value: String(prefs.weekStart), options: WEEK_STARTS.map((iso) => ({ value: String(iso), label: fmt.weekdayLong(iso + 3) })), onChange: (chosen) => onChange({ weekStart: Number(chosen) }) },
    { label: t('cal.settings.clock'), value: prefs.clock, options: CLOCKS.map((value) => ({ value, label: t(`cal.clock.${value}`) })), onChange: (chosen) => onChange({ clock: CLOCKS.find((value) => value === chosen) ?? 'auto' }) },
  ]
  return (
    <Section title={t('cal.settings.looks')}>
      <Stack gap={3}>
        <Choices choices={choices} />
        <Switch label={t('cal.settings.weekends')} checked={prefs.showWeekends} onChange={(showWeekends) => onChange({ showWeekends })} />
        <Switch label={t('cal.settings.weekNumbers')} checked={prefs.showWeekNumbers} onChange={(showWeekNumbers) => onChange({ showWeekNumbers })} />
      </Stack>
    </Section>
  )
}

function Events({ onChange }: { onChange: Change }) {
  const env = useEnv()
  const { t, prefs } = env
  const reminders = REMINDERS.map((minutes) => ({ value: String(minutes ?? ''), label: minutes === null ? t('cal.settings.reminderNone') : reminderText(minutes, false, env) }))
  return (
    <Section title={t('cal.settings.events')}>
      <Stack gap={3}>
        <Select label={t('cal.settings.length')} value={String(prefs.eventMinutes)} options={LENGTHS.map((n) => ({ value: String(n), label: t('cal.minutes', { n }) }))} onChange={(chosen) => onChange({ eventMinutes: Number(chosen) })} />
        <Stack gap={1}>
          <Switch label={t('cal.settings.quick')} checked={prefs.quickMeetings} onChange={(quickMeetings) => onChange({ quickMeetings })} />
          <Text tone="muted" size="small">{t('cal.settings.quickHint', { minutes: usualMinutes({ ...prefs, quickMeetings: true }) })}</Text>
        </Stack>
        <Stack gap={1}>
          <Select label={t('cal.settings.reminder')} value={String(prefs.defaultReminder ?? '')} options={reminders} onChange={(chosen) => onChange({ defaultReminder: chosen === '' ? null : Number(chosen) })} />
          <Text tone="muted" size="small">{t('cal.settings.reminderHint')}</Text>
        </Stack>
      </Stack>
    </Section>
  )
}

function Declining({ onChange }: { onChange: Change }) {
  const { t, prefs, displayZone: zone } = useEnv()
  const { declining } = prefs
  return (
    <Stack gap={1}>
      <Switch label={t('cal.decline')} checked={declining !== null} onChange={(isOn) => onChange({ declining: isOn ? { zone, note: t('cal.decline.usual') } : null })} />
      <Text tone="muted" size="small">{t('cal.decline.hint')}</Text>
      {declining ? <TextField label={t('cal.decline.note')} value={declining.note} maxLength={LONGEST_NOTE} onCommit={(note) => onChange({ declining: { zone, note } })} /> : null}
    </Stack>
  )
}

function Zones({ onChange }: { onChange: Change }) {
  const { t, fmt, locale, now, prefs } = useEnv()
  const { clocks, secondZone } = prefs
  const zones = zoneOptions(now, locale, fmt).map(({ value, text }) => ({ value, label: text }))
  const next = zones.find(({ value }) => !clocks.includes(value))
  const change = (at: number, zone: string) => onChange({ clocks: [...new Set(clocks.map((held, index) => (index === at ? zone : held)))] })
  return (
    <>
      <Section title={t('cal.settings.zones')}>
        <Select search label={t('cal.zone.second')} value={secondZone ?? ''} options={[{ value: '', label: t('cal.zone.none') }, ...zones]} onChange={(zone) => onChange({ secondZone: zone === '' ? null : zone })} />
      </Section>
      <Section title={t('cal.clocks')} hint={t('cal.clocks.hint')}>
        <Stack gap={2}>
          {clocks.map((zone, at) => (
            <Row key={zone} gap={1}>
              <Select search label={t('cal.clocks.city')} value={zone} options={zones} onChange={(chosen) => change(at, chosen)} />
              <IconButton icon="close" label={t('cal.clocks.remove')} onPress={() => onChange({ clocks: clocks.filter((held) => held !== zone) })} />
            </Row>
          ))}
          {clocks.length < MOST_CLOCKS && next ? <Row><Button onPress={() => onChange({ clocks: [...clocks, next.value] })}>{t('cal.clocks.add')}</Button></Row> : null}
        </Stack>
      </Section>
    </>
  )
}

export function Settings({ onChange, onExport, onClose }: Props) {
  const { t } = useEnv()
  return (
    <SidePanel label={t('cal.settings.title')} onClose={onClose}>
      <Stack gap={4}>
        <Looks onChange={onChange} />
        <Events onChange={onChange} />
        <Section title={t('cal.settings.work')} hint={t('cal.settings.workHint')}>
          <Stack gap={3}>
            <WorkHours onChange={(work) => onChange({ work })} />
            <Declining onChange={onChange} />
          </Stack>
        </Section>
        <Zones onChange={onChange} />
        <Section title={t('cal.export.all')} hint={t('cal.export.allHint')}>
          <Row><Button onPress={onExport}>{t('cal.export.start')}</Button></Row>
        </Section>
      </Stack>
    </SidePanel>
  )
}
