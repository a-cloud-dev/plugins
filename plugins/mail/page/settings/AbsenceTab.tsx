import { Button, Checkbox, DateField, Form, Section, Switch, Text, TextField, useState, useT } from '@a-cloud/ui'
import { put } from '../generated.ts'
import { asDay, joined } from '../shared/moments.ts'
import type { TabProps } from './tab.ts'

const DAY = 86_400_000
const dayOf = (at: string | null, back = 0): string => (at ? asDay(new Date(new Date(at).getTime() - back)) : '')

export function AbsenceTab({ view, teller, here }: TabProps) {
  const t = useT()
  const { absence } = view
  const [on, setOn] = useState(absence.enabled)
  const [subject, setSubject] = useState(absence.subject)
  const [text, setText] = useState(absence.text)
  const [first, setFirst] = useState(dayOf(absence.start))
  const [last, setLast] = useState(dayOf(absence.end, DAY))
  const [known, setKnown] = useState(absence.known)
  const save = (enabled: boolean) => {
    const start = joined(first, '00:00')
    const final = joined(last, '00:00')
    const end = final ? new Date(final.getFullYear(), final.getMonth(), final.getDate() + 1) : null
    return teller.run('put', put('/absence'), { enabled, subject, text, known, start: start?.toISOString() ?? null, end: end?.toISOString() ?? null }, here, t('saved'))
  }
  const flip = async (next: boolean) => {
    setOn(next)
    if (!next && absence.enabled && !(await save(false))) setOn(true)
  }
  return (
    <Section title={t('tab.absence')} hint={t('absence.why')}>
      <Form onSubmit={() => void save(on)}>
        <Switch label={t('absence.on')} checked={on} onChange={(next) => void flip(next)} />
        <DateField label={t('absence.first')} value={first} onChange={setFirst} />
        <DateField label={t('absence.last')} value={last} min={first} onChange={setLast} />
        <TextField label={t('subject')} value={subject} maxLength={200} onChange={setSubject} />
        <TextField label={t('message')} value={text} multiline maxLength={4000} onChange={setText} />
        <Checkbox label={t('absence.known')} checked={known} onChange={setKnown} />
        <Text tone="muted" size="small">{t('absence.once')}</Text>
        <Button variant="filled" type="submit" disabled={teller.busy}>{t('save')}</Button>
      </Form>
    </Section>
  )
}
