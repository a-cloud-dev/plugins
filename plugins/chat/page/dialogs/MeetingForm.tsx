import { Button, DateField, Dialog, Form, Row, Select, Text, TextField, TimeField, useState, useT } from '@a-cloud/ui'
import { FreeTimes } from './FreeTimes.tsx'
import type { Act } from '../shared/act.ts'
import { dayKey } from '../shared/clock.ts'
import type { Slot } from '../shared/free.ts'
import { spanFrom, type Span } from '../shared/meeting.ts'
import { PeoplePicker, type Chosen } from '../shared/PeoplePicker.tsx'

const REPEATS = ['', 'daily', 'workdays', 'weekly', 'monthly'] as const
const LENGTHS = ['15', '30', '45', '60', '90', '120'] as const
const OWN = 'own'

export type Shape = { title: string; about: string; people: Chosen[]; day: string; time: string; minutes: string; repeat: string | null }
type Words = { title: string; about: string; submit: string }
type Props = { words: Words; first: Shape; others?: string[]; allDay?: boolean; isKept?: boolean; act: Act; onSend: (shape: Shape, span: Span) => Promise<string>; onClose: () => void }

const slotOf = (span: Span | null): Slot | null => (span === null ? null : { start: Date.parse(span.starts_at), end: Date.parse(span.ends_at) })
const lengths = (minutes: string): string[] => [...new Set([...LENGTHS, minutes])].sort((one, other) => Number(one) - Number(other))

function Times({ shape, first, isWrong, change }: { shape: Shape; first: Shape; isWrong: boolean; change: (part: Partial<Shape>) => void }) {
  const t = useT()
  const today = dayKey(Date.now())
  return (
    <>
      <DateField label={t('remind.day')} value={shape.day} min={first.day < today ? first.day : today} onChange={(day) => change({ day })} />
      <TimeField label={t('meeting.start')} value={shape.time} onChange={(time) => change({ time })} error={isWrong ? t('remind.badTime') : undefined} />
      <Select label={t('meeting.length')} value={shape.minutes} options={lengths(first.minutes).map((value) => ({ value, label: t('meeting.minutes').replace('{count}', value) }))} onChange={(minutes) => change({ minutes })} />
    </>
  )
}

export function MeetingForm({ words, first, others = [], allDay = false, isKept = false, act, onSend, onClose }: Props) {
  const t = useT()
  const [shape, setShape] = useState(first)
  const [busy, setBusy] = useState(false)
  const [problem, setProblem] = useState('')
  const change = (part: Partial<Shape>) => setShape((before) => ({ ...before, ...part }))
  const span = spanFrom(shape.day, shape.time, Number(shape.minutes))
  const slot = slotOf(span)
  const own = isKept ? slotOf(spanFrom(first.day, first.time, Number(first.minutes))) : null
  const repeats = [...(first.repeat === null ? [{ value: OWN, label: t('meeting.repeat.own') }] : []), ...REPEATS.map((value) => ({ value, label: t(`meeting.repeat.${value === '' ? 'never' : value}`) }))]
  const send = async () => {
    if (!span) return
    setBusy(true)
    const reason = await onSend(shape, span)
    setBusy(false)
    if (reason === '') onClose()
    else setProblem(reason)
  }
  return (
    <Dialog title={words.title} description={words.about} open onClose={onClose}>
      <Form label={words.title} error={problem === '' ? undefined : problem} onSubmit={() => void send()}>
        <TextField label={t('meeting.title')} placeholder={t('meeting.example')} value={shape.title} onChange={(title) => change({ title })} maxLength={120} required />
        <PeoplePicker label={t('meeting.people')} chosen={shape.people} onChange={(people) => change({ people })} act={act} />
        {others.length === 0 ? null : <Text tone="muted">{t('meeting.others').replace('{names}', others.join(', '))}</Text>}
        {allDay ? <Text tone="muted">{t('meeting.wholeDay')}</Text> : null}
        <Row gap={2} wrap>
          {allDay ? null : <Times shape={shape} first={first} isWrong={span === null} change={change} />}
          <Select label={t('meeting.repeat')} value={shape.repeat ?? OWN} options={repeats} onChange={(repeat) => change({ repeat: repeat === OWN ? null : repeat })} />
        </Row>
        {allDay || slot === null ? null : <FreeTimes people={shape.people} day={shape.day} slot={slot} own={own} act={act} onTake={(time) => change({ time })} />}
        <TextField label={t('meeting.words')} value={shape.about} onChange={(about) => change({ about })} multiline maxLength={2000} />
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={busy || shape.title.trim() === '' || !span}>{words.submit}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
