import { Button, DateField, Form, Row, Section, Switch, Text, TextField, useState, useT } from '@a-cloud/ui'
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
  const save = (enabled: boolean) => {
    const start = joined(first, '00:00')
    const final = joined(last, '00:00')
    const end = final ? new Date(final.getFullYear(), final.getMonth(), final.getDate() + 1) : null
    return teller.run('put', put('/absence'), { enabled, subject, text, start: start?.toISOString() ?? null, end: end?.toISOString() ?? null }, here, t('saved'))
  }
  const flip = (next: boolean) => {
    setOn(next)
    if (!next && absence.enabled) void save(false)
  }
  return (
    <Section title={t('tab.absence')} hint={t('absence.why')}>
      <Form onSubmit={() => void save(on)}>
        <Switch label={t('absence.on')} checked={on} onChange={flip} />
        <Row gap={2}>
          <DateField label={t('absence.first')} value={first} onChange={setFirst} />
          <DateField label={t('absence.last')} value={last} min={first} onChange={setLast} />
        </Row>
        <TextField label={t('subject')} value={subject} maxLength={200} onChange={setSubject} />
        <TextField label={t('message')} value={text} multiline maxLength={4000} onChange={setText} />
        <Text tone="muted" size="small">{t('absence.once')}</Text>
        <Button variant="filled" type="submit" disabled={teller.busy}>{t('save')}</Button>
      </Form>
    </Section>
  )
}
