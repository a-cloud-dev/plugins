import { Button, IconButton, Row, Select, Stack, TimeField, useState } from '@a-cloud/ui'
import { useEnv } from '@/app/state/env'
import { dayReminderOf, minutesOfDay, reminderText } from '@/app/state/reminders'
import { NumberField } from './EditorRepeat.tsx'

type Props = { minutes: readonly number[]; allDay: boolean; most?: number; onChange: (minutes: number[]) => void }
type OneProps = { value: number; onChange: (minutes: number) => void }

const TIMED = [0, 5, 10, 15, 30, 60, 120, 1440, 2880, 10080]
const WHOLE_DAY = [-540, 900, 2340, 9540]
const UNITS = [
  ['1', 'cal.repeat.unit.minutes', 'cal.repeat.unit.minutes.one'],
  ['60', 'cal.repeat.unit.hours', 'cal.repeat.unit.hours.one'],
  ['1440', 'cal.repeat.unit.days', 'cal.repeat.unit.days.one'],
  ['10080', 'cal.repeat.unit.weeks', 'cal.repeat.unit.weeks.one'],
] as const
const LONGEST = 40_320
const MOST_DAYS = 28
const CUSTOM = 'custom'
const EVENING_BEFORE = 900
const USUAL = 10

const clockText = (minutes: number) => `${String(Math.floor(minutes / 60)).padStart(2, '0')}:${String(minutes % 60).padStart(2, '0')}`

function OwnTimed({ value, onChange }: OneProps) {
  const { t } = useEnv()
  const [size, setSize] = useState(() => [10080, 1440, 60].find((unit) => value > 0 && value % unit === 0) ?? 1)
  const choose = (unit: string) => {
    const next = Number(unit)
    setSize(next)
    onChange(Math.min(LONGEST, Math.round(value / size) * next))
  }
  return (
    <>
      <NumberField label={t('cal.reminder.amount')} value={Math.round(value / size)} least={0} most={Math.floor(LONGEST / size)} onChange={(amount) => onChange(amount * size)} />
      <Select label={t('cal.repeat.unit')} value={String(size)} options={UNITS.map(([unit, many, one]) => ({ value: unit, label: t(value === size ? one : many) }))} onChange={choose} />
    </>
  )
}

function OwnDay({ value, onChange }: OneProps) {
  const { t, prefs } = useEnv()
  const { days, at } = dayReminderOf(value)
  const take = (time: string) => {
    const [hours = 0, minutes = 0] = time.split(':').map(Number)
    onChange(minutesOfDay({ days, at: hours * 60 + minutes }))
  }
  return (
    <>
      <NumberField label={t('cal.reminder.daysAhead')} value={days} least={0} most={MOST_DAYS} onChange={(next) => onChange(minutesOfDay({ days: next, at }))} />
      <TimeField clock={prefs.clock} label={t('cal.time')} value={clockText(at)} onChange={(time) => time && take(time)} />
    </>
  )
}

function One({ value, allDay, onChange, onRemove }: OneProps & { allDay: boolean; onRemove: () => void }) {
  const env = useEnv()
  const { t } = env
  const [isOwn, setOwn] = useState(false)
  const known = [...new Set([...(allDay ? WHOLE_DAY : TIMED), value])].sort((one, other) => one - other)
  const options = [...known.map((minutes) => ({ value: String(minutes), label: reminderText(minutes, allDay, env) })), { value: CUSTOM, label: t('cal.repeat.custom') }]
  const Own = allDay ? OwnDay : OwnTimed
  return (
    <Row gap={1} align="end">
      {isOwn ? <Own value={value} onChange={onChange} /> : <Select label={t('cal.notification')} value={String(value)} options={options} onChange={(chosen) => (chosen === CUSTOM ? setOwn(true) : onChange(Number(chosen)))} />}
      <IconButton icon="close" label={t('cal.notification.remove')} onPress={onRemove} />
    </Row>
  )
}

export function EditorAlerts({ minutes, allDay, most = 5, onChange }: Props) {
  const { t } = useEnv()
  return (
    <Stack gap={2}>
      {minutes.map((value, index) => (
        <One key={`${allDay}-${index}`} value={value} allDay={allDay} onChange={(next) => onChange(minutes.map((held, at) => (at === index ? next : held)))} onRemove={() => onChange(minutes.filter((_, at) => at !== index))} />
      ))}
      {minutes.length < most ? <Row><Button onPress={() => onChange([...minutes, allDay ? EVENING_BEFORE : USUAL])}>{t('cal.notification.add')}</Button></Row> : null}
    </Stack>
  )
}
