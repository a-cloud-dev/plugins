import { Checkbox, TextField } from '@/ui/Fields'
import { DateField, Select } from '@/ui/kit'
import type { RecurrenceRule } from '../engine/model'
import { useEnv } from '../state/env'
import { endOfRule, LONGEST_INTERVAL, MOST_REPEATS, monthlyDaysOf, REPEAT_UNITS, WEEKDAYS, withDay, withEnd, withUnit, type RepeatEnd, type RepeatUnit } from '../state/repeat'
import { nthText } from '../state/repeatText'

type Props = { rule: RecurrenceRule; date: string; onChange: (rule: RecurrenceRule) => void }

const FIRST_MONDAY = 4
const DEFAULT_COUNT = 10

function NumberBox({ label, value, most, onChange }: { label: string; value: number; most: number; onChange: (value: number) => void }) {
  const take = (text: string) => {
    const next = Number(text)
    if (Number.isInteger(next) && next >= 1 && next <= most) onChange(next)
  }
  return <TextField filled className="w-20" type="number" min={1} max={most} label={label} defaultValue={value} onChange={(event) => take(event.target.value)} />
}

function Every({ rule, date, onChange }: Props) {
  const { t } = useEnv()
  const unit = REPEAT_UNITS.find((candidate) => candidate === rule.frequency) ?? 'weekly'
  const labelOf = (value: RepeatUnit) => t((rule.interval ?? 1) === 1 ? `cal.repeat.unit.${value}.one` : `cal.repeat.unit.${value}`)
  return (
    <div className="flex flex-wrap items-center gap-2">
      <span>{t('cal.repeat.every')}</span>
      <NumberBox label={t('cal.repeat.interval')} value={rule.interval ?? 1} most={LONGEST_INTERVAL} onChange={(interval) => onChange({ ...rule, interval })} />
      <div className="w-32"><Select field width={128} label={t('cal.repeat.unit')} value={unit} options={REPEAT_UNITS.map((value) => ({ value, label: labelOf(value) }))} onChange={(next: RepeatUnit) => onChange(withUnit(rule, next, date))} /></div>
    </div>
  )
}

function Days({ rule, onChange }: Props) {
  const { t, fmt } = useEnv()
  return (
    <div role="group" aria-label={t('cal.repeat.days')} className="flex flex-wrap gap-x-3 gap-y-1">
      {WEEKDAYS.map((day, index) => (
        <Checkbox key={day} label={fmt.weekdayShort(FIRST_MONDAY + index)} checked={rule.byDay?.some((entry) => entry.day === day) ?? false} onChange={(event) => onChange(withDay(rule, day, event.target.checked))} />
      ))}
    </div>
  )
}

function MonthlyBy({ rule, date, onChange }: Props) {
  const { t, fmt } = useEnv()
  const days = monthlyDaysOf(date)
  const options = [
    { value: 'day', label: t('cal.repeat.onDay', { n: Number(date.slice(8)) }) },
    ...days.map((day) => ({ value: String(day.nthOfPeriod), label: t('cal.repeat.onNth', { day: nthText(day, { t, fmt }) }) })),
  ]
  const { byDay, ...plain } = rule
  const pick = (value: string) => onChange(value === 'day' ? plain : { ...plain, byDay: days.filter((day) => String(day.nthOfPeriod) === value) })
  return <div className="w-60"><Select field width={240} label={t('cal.repeat.monthlyBy')} value={byDay?.length ? String(byDay[0]?.nthOfPeriod) : 'day'} options={options} onChange={pick} /></div>
}

function Ends({ rule, date, onChange }: Props) {
  const { t, locale } = useEnv()
  const end = endOfRule(rule)
  const start: Record<RepeatEnd['kind'], RepeatEnd> = { never: { kind: 'never' }, on: { kind: 'on', date }, after: { kind: 'after', count: DEFAULT_COUNT } }
  return (
    <div className="flex flex-wrap items-center gap-2">
      <span>{t('cal.repeat.ends')}</span>
      <div className="w-32"><Select field width={128} label={t('cal.repeat.ends')} value={end.kind} options={(['never', 'on', 'after'] as const).map((value) => ({ value, label: t(`cal.repeat.ends.${value}`) }))} onChange={(kind) => onChange(withEnd(rule, start[kind]))} /></div>
      {end.kind === 'on' ? (
        <div className="w-36">
          <DateField compact locale={locale} label={t('cal.repeat.endDate')} openLabel={t('cal.repeat.endDate')} min={date} value={end.date} onChange={(next) => next && next >= date && onChange(withEnd(rule, { kind: 'on', date: next }))} />
        </div>
      ) : null}
      {end.kind === 'after' ? (
        <>
          <NumberBox label={t('cal.repeat.count')} value={end.count} most={MOST_REPEATS} onChange={(count) => onChange(withEnd(rule, { kind: 'after', count }))} />
          <span>{t('cal.repeat.times')}</span>
        </>
      ) : null}
    </div>
  )
}

export function RepeatFields(props: Props) {
  const { frequency } = props.rule
  return (
    <div className="flex flex-col gap-2 py-1 pl-2">
      <Every {...props} />
      {frequency === 'weekly' ? <Days {...props} /> : null}
      {frequency === 'monthly' ? <MonthlyBy {...props} /> : null}
      <Ends {...props} />
    </div>
  )
}
