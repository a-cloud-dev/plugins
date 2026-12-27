import { DateField, Row, Select, Stack, Text, TextField, ToggleChip, useState } from '@a-cloud/ui'
import type { RecurrenceRule } from '@/app/engine/model'
import type { EditorDraft } from '@/app/state/editorDraft'
import { useEnv } from '@/app/state/env'
import { endOfRule, LONGEST_INTERVAL, monthlyDaysOf, MOST_REPEATS, REPEAT_CHOICES, REPEAT_UNITS, ruleForChoice, WEEKDAYS, withDay, withEnd, withUnit, type RepeatEnd } from '@/app/state/repeat'
import { nthText, ruleText } from '@/app/state/repeatText'

export type Repeated = Pick<EditorDraft, 'repeat' | 'startDate' | 'recurrenceRule'>
type RuleProps = { rule: RecurrenceRule; date: string; onChange: (rule: RecurrenceRule) => void }

const FIRST_MONDAY = 4
const USUAL_COUNT = 10
const ENDS = ['never', 'on', 'after'] as const

export function NumberField({ label, value, least = 1, most, onChange }: { label: string; value: number; least?: number; most: number; onChange: (value: number) => void }) {
  const [written, setWritten] = useState({ text: String(value), value })
  if (written.value !== value) setWritten({ text: String(value), value })
  const take = (text: string) => {
    const next = Number(text)
    const isFit = text.trim() !== '' && Number.isInteger(next) && next >= least && next <= most
    setWritten({ text, value: isFit ? next : value })
    if (isFit && next !== value) onChange(next)
  }
  return <TextField label={label} value={written.text} maxLength={6} onChange={take} />
}

function Every({ rule, date, onChange }: RuleProps) {
  const { t } = useEnv()
  const unit = REPEAT_UNITS.find((candidate) => candidate === rule.frequency) ?? 'weekly'
  const isOne = (rule.interval ?? 1) === 1
  return (
    <Row gap={2}>
      <NumberField label={t('cal.repeat.interval')} value={rule.interval ?? 1} most={LONGEST_INTERVAL} onChange={(interval) => onChange({ ...rule, interval })} />
      <Select label={t('cal.repeat.unit')} value={unit} options={REPEAT_UNITS.map((value) => ({ value, label: t(isOne ? `cal.repeat.unit.${value}.one` : `cal.repeat.unit.${value}`) }))} onChange={(chosen) => onChange(withUnit(rule, REPEAT_UNITS.find((one) => one === chosen) ?? unit, date))} />
    </Row>
  )
}

function Days({ rule, onChange }: RuleProps) {
  const { t, fmt } = useEnv()
  return (
    <Stack gap={1}>
      <Text tone="muted" size="small">{t('cal.repeat.days')}</Text>
      <Row gap={1} wrap>
        {WEEKDAYS.map((day, index) => <ToggleChip key={day} label={fmt.weekdayShort(FIRST_MONDAY + index)} pressed={rule.byDay?.some((entry) => entry.day === day) ?? false} onChange={(isOn) => onChange(withDay(rule, day, isOn))} />)}
      </Row>
    </Stack>
  )
}

function MonthlyBy({ rule, date, onChange }: RuleProps) {
  const { t, fmt } = useEnv()
  const days = monthlyDaysOf(date)
  const { byDay, ...plain } = rule
  const options = [
    { value: 'day', label: t('cal.repeat.onDay', { n: Number(date.slice(8)) }) },
    ...days.map((day) => ({ value: String(day.nthOfPeriod), label: t('cal.repeat.onNth', { day: nthText(day, { t, fmt }) }) })),
  ]
  const pick = (value: string) => onChange(value === 'day' ? plain : { ...plain, byDay: days.filter((day) => String(day.nthOfPeriod) === value) })
  return <Select label={t('cal.repeat.monthlyBy')} value={byDay?.length ? String(byDay[0]?.nthOfPeriod) : 'day'} options={options} onChange={pick} />
}

function Ends({ rule, date, onChange }: RuleProps) {
  const { t } = useEnv()
  const end = endOfRule(rule)
  const first: Record<RepeatEnd['kind'], RepeatEnd> = { never: { kind: 'never' }, on: { kind: 'on', date }, after: { kind: 'after', count: USUAL_COUNT } }
  const choose = (chosen: string) => onChange(withEnd(rule, first[ENDS.find((kind) => kind === chosen) ?? 'never']))
  return (
    <Row gap={2}>
      <Select label={t('cal.repeat.ends')} value={end.kind} options={ENDS.map((kind) => ({ value: kind, label: t(`cal.repeat.ends.${kind}`) }))} onChange={choose} />
      {end.kind === 'on' ? <DateField label={t('cal.repeat.endDate')} min={date} value={end.date} onChange={(next) => next && next >= date && onChange(withEnd(rule, { kind: 'on', date: next }))} /> : null}
      {end.kind === 'after' ? <NumberField label={t('cal.repeat.count')} value={end.count} most={MOST_REPEATS} onChange={(count) => onChange(withEnd(rule, { kind: 'after', count }))} /> : null}
    </Row>
  )
}

export function EditorRepeat({ draft, set }: { draft: Repeated; set: (change: Partial<Repeated>) => void }) {
  const { t, fmt, locale } = useEnv()
  const { repeat, startDate, recurrenceRule: rule } = draft
  const choose = (chosen: string) => {
    const next = REPEAT_CHOICES.find((choice) => choice === chosen) ?? 'none'
    set({ repeat: next, recurrenceRule: ruleForChoice(next, startDate, rule) })
  }
  const own: RuleProps | null = repeat === 'custom' && rule ? { rule, date: startDate, onChange: (next) => set({ recurrenceRule: next }) } : null
  return (
    <Stack gap={2}>
      <Select label={t('cal.repeat')} value={repeat} options={REPEAT_CHOICES.map((value) => ({ value, label: t(`cal.repeat.${value}`) }))} onChange={choose} />
      {own ? (
        <>
          <Every {...own} />
          {own.rule.frequency === 'weekly' ? <Days {...own} /> : null}
          {own.rule.frequency === 'monthly' ? <MonthlyBy {...own} /> : null}
          <Ends {...own} />
          <Text tone="muted" size="small">{ruleText(own.rule, startDate, { t, fmt, locale })}</Text>
        </>
      ) : null}
    </Stack>
  )
}
