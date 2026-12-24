import { useState } from 'react'
import { PlusIcon, XIcon } from 'lucide-react'
import { Button, IconButton } from '@/ui/Button'
import { InlineInput, Select, TimeField } from '@/ui/kit'
import { useEnv } from '../state/env'
import { dayReminderOf, minutesOfDay, reminderText } from '../state/reminders'
import { clockOf } from './clock'

type Props = { minutes: readonly number[]; allDay: boolean; most?: number; onChange: (minutes: number[]) => void }
type RowProps = { value: number; allDay: boolean; onChange: (minutes: number) => void; onRemove: () => void }

const TIMED = [0, 5, 10, 15, 30, 60, 120, 1440, 2880, 10080]
const WHOLE_DAY = [-540, 900, 2340, 9540]
const UNITS = [
  ['1', 'cal.repeat.unit.minutes', 'cal.repeat.unit.minutes.one'],
  ['60', 'cal.repeat.unit.hours', 'cal.repeat.unit.hours.one'],
  ['1440', 'cal.repeat.unit.days', 'cal.repeat.unit.days.one'],
  ['10080', 'cal.repeat.unit.weeks', 'cal.repeat.unit.weeks.one'],
] as const
const LONGEST = 40_320
const CUSTOM = 'custom'

const amountOf = (text: string, most: number) => Math.min(most, Math.max(0, Number.parseInt(text, 10) || 0))

function CustomTimed({ value, onChange }: Pick<RowProps, 'value' | 'onChange'>) {
  const { t } = useEnv()
  const [size, setSize] = useState(() => [10080, 1440, 60].find((unit) => value > 0 && value % unit === 0) ?? 1)
  return (
    <div className="flex items-center gap-1">
      <InlineInput label={t('cal.reminder.amount')} width={56} value={String(Math.round(value / size))} onChange={(event) => onChange(amountOf(event.target.value, LONGEST / size) * size)} />
      <Select field label={t('cal.repeat.unit')} width={120} value={String(size)} options={UNITS.map(([unit, many, one]) => ({ value: unit, label: t(value === size ? one : many) }))} onChange={(unit) => { setSize(Number(unit)); onChange(Math.min(LONGEST, Math.round(value / size) * Number(unit))) }} />
    </div>
  )
}

function CustomDay({ value, onChange }: Pick<RowProps, 'value' | 'onChange'>) {
  const { t, fmt } = useEnv()
  const { days, at } = dayReminderOf(value)
  return (
    <div className="flex items-center gap-2">
      <InlineInput label={t('cal.reminder.daysAhead')} width={56} value={String(days)} onChange={(event) => onChange(minutesOfDay({ days: amountOf(event.target.value, 28), at }))} />
      <span className="text-sm text-muted-foreground">{t('cal.reminder.daysAhead')}</span>
      <div className="w-24"><TimeField {...clockOf(fmt)} label={t('cal.time')} value={at} onChange={(time) => onChange(minutesOfDay({ days, at: time }))} /></div>
    </div>
  )
}

function Row({ value, allDay, onChange, onRemove }: RowProps) {
  const env = useEnv()
  const { t } = env
  const [isCustom, setCustom] = useState(false)
  const presets = allDay ? WHOLE_DAY : TIMED
  const options = [...new Set([...presets, value])].sort((a, b) => a - b).map((minutes) => ({ value: String(minutes), label: reminderText(minutes, allDay, env) }))
  const pick = (picked: string) => (picked === CUSTOM ? setCustom(true) : onChange(Number(picked)))
  return (
    <li className="flex items-center gap-1">
      <div className="min-w-0 flex-1">
        {!isCustom ? <Select field width={280} label={t('cal.notification')} value={String(value)} options={[...options, { value: CUSTOM, label: t('cal.repeat.custom') }]} onChange={pick} /> : allDay ? <CustomDay value={value} onChange={onChange} /> : <CustomTimed value={value} onChange={onChange} />}
      </div>
      <IconButton small icon={XIcon} label={t('cal.notification.remove')} onClick={onRemove} />
    </li>
  )
}

export function ReminderList({ minutes, allDay, most = 5, onChange }: Props) {
  const { t } = useEnv()
  return (
    <div className="flex w-full flex-col gap-1">
      <ul className="flex flex-col gap-1">
        {minutes.map((value, index) => (
          <Row key={index} value={value} allDay={allDay} onChange={(next) => onChange(minutes.map((held, at) => (at === index ? next : held)))} onRemove={() => onChange(minutes.filter((_, at) => at !== index))} />
        ))}
      </ul>
      {minutes.length < most ? (
        <div>
          <Button compact icon={PlusIcon} onClick={() => onChange([...minutes, allDay ? 900 : 10])}>{t('cal.notification.add')}</Button>
        </div>
      ) : null}
    </div>
  )
}
