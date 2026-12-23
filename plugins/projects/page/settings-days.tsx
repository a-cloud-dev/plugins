import { DateField, IconButton, Row, Section, Stack, Text, ToggleChip, useState } from '@a-cloud/ui'
import { put } from './generated.ts'
import { addDays, dateOf, useText } from './model.ts'
import type { SettingsProps } from './settings.tsx'

const MONDAY = '2026-01-05'
const WEEK = [0, 1, 2, 3, 4, 5, 6]

export function WorkingDays({ project, daysOff, send }: SettingsProps) {
  const t = useText()
  const [date, setDate] = useState('')
  const { weekdays, dates } = daysOff
  const save = (changes: Partial<typeof daysOff>) => send('put', put(`/projects/${project.key}`), { project: { daysOff: { ...daysOff, ...changes } } })
  const dayName = (day: number) => new Intl.DateTimeFormat(t('prj.locale'), { weekday: 'long', timeZone: 'UTC' }).format(new Date(`${addDays(MONDAY, day)}T00:00:00Z`))
  const toggle = (day: number, works: boolean) => void save({ weekdays: works ? weekdays.filter((entry) => entry !== day) : [...weekdays, day] })
  const add = async (picked: string) => {
    setDate(picked)
    if (picked !== '' && (await save({ dates: [...dates, picked] }))) setDate('')
  }
  return (
    <Section title={t('prj.days.title')} hint={t('prj.days.hint')}>
      <Stack gap={3}>
        <Row gap={2} wrap>
          {WEEK.map((day) => <ToggleChip key={day} label={dayName(day)} pressed={!weekdays.includes(day)} onChange={(works) => toggle(day, works)} />)}
        </Row>
        <DateField label={t('prj.days.add')} value={date} onChange={(picked) => void add(picked)} />
        {dates.length === 0 ? null : (
          <Row gap={2} wrap>
            {dates.map((day) => (
              <Row key={day} gap={1}>
                <Text>{dateOf(day, t)}</Text>
                <IconButton icon="close" label={`${t('prj.days.remove')}: ${dateOf(day, t)}`} onPress={() => void save({ dates: dates.filter((entry) => entry !== day) })} />
              </Row>
            ))}
          </Row>
        )}
      </Stack>
    </Section>
  )
}
