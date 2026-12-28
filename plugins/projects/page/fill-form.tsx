import { AppHeader, Button, Callout, DateField, FileField, Form, List, Menu, Row, Section, Select, Stack, Text, TextField, Toast, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { HeadActions } from './head-actions.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { ListItem } from './fitting.tsx'
import { PLAIN } from './form-editor.tsx'
import { get, post } from './generated.ts'
import { EMPTY, dateTime, PRIORITIES, useText } from './model.ts'
import { OwnInput, type OwnValue } from './own-field.tsx'
import { pairOf } from './pairs.ts'
import { Shell } from './shell.tsx'
import type { AskedForm, Frame, Question } from './types.ts'

export type Answers = Record<string, OwnValue>

const SIGNALS: Record<string, 'gray' | 'blue' | 'green'> = { todo: 'gray', progress: 'blue', done: 'green' }

const isAnswered = (value: OwnValue | undefined) => (typeof value === 'string' ? value.trim() !== '' : Array.isArray(value) ? value.length > 0 : value !== undefined && value !== null)

const isChosen = (value: OwnValue | undefined, wanted: string) => (Array.isArray(value) ? value.includes(wanted) : value !== undefined && value !== null && (String(value) === wanted || pairOf(String(value)).first === wanted))

function shownOf(questions: Question[], answers: Answers): Question[] {
  const shown: Question[] = []
  for (const question of questions) {
    const { when } = question
    if (!when || (shown.some(({ field }) => field === when.field) && isChosen(answers[when.field], when.value))) shown.push(question)
  }
  return shown
}

export const isComplete = (questions: Question[], answers: Answers) => shownOf(questions, answers).every(({ field, needed }) => !needed || isAnswered(answers[field]))

function Input({ form, question, value, onChange }: { form: AskedForm; question: Question; value: OwnValue | undefined; onChange: (value: OwnValue) => void }) {
  const t = useText()
  const { field, needed } = question
  const own = form.fields.find(({ id }) => field === `own:${id}`)
  const name = question.title || own?.name || t(PLAIN[field] ?? field)
  const label = needed && field !== 'summary' && field !== 'description' ? t('prj.form.needed', { name }) : name
  const text = value === undefined || value === null ? '' : String(value)
  const none = { value: '', label: EMPTY }
  if (own) return <OwnInput field={{ ...own, name: label }} value={value} people={[]} onChange={onChange} />
  if (field === 'priority') return <Select label={label} value={text} options={[none, ...PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key) }))]} onChange={(next) => onChange(next === '' ? null : Number(next))} />
  if (field === 'component') return <Select label={label} value={text} options={[none, ...form.components.map(({ id, name }) => ({ value: String(id), label: name }))]} onChange={(next) => onChange(next === '' ? null : Number(next))} />
  if (field === 'files') return <FileField label={label} multiple onChange={(picked) => onChange(picked.map((file) => file.id))} />
  if (field === 'dueDate') return <DateField label={label} value={text} onChange={onChange} />
  return <TextField label={label} multiline={field === 'description'} required={needed} maxLength={field === 'description' ? 10000 : 255} value={text} onChange={onChange} />
}

export function FillForm({ frame, form, sent }: { frame: Frame; form: AskedForm; sent: boolean }) {
  const t = useText()
  const visit = useTurn()
  const [error, setError] = useState('')
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [answers, setAnswers] = useState<Answers>({})
  const [busy, setBusy] = useState(false)
  const [copied, setCopied] = useState(0)
  const [again, setAgain] = useState(false)
  const questions = shownOf(form.questions, answers)
  const back = get(`/forms/${form.id}`)
  const submit = async () => {
    if (busy) return
    setBusy(true)
    const { files, ...told } = Object.fromEntries(questions.filter(({ field }) => field in answers).map(({ field }) => [field, answers[field]!]))
    const errors = await visit('post', post(`/forms/${form.id}`), { answers: told }, Array.isArray(files) ? { files } : {})
    const refused = Object.values(errors)[0] ?? ''
    setError(refused)
    if (refused === '') {
      setAnswers({})
      setAgain(false)
    }
    setBusy(false)
  }
  const isDone = sent && !again && error === ''
  return (
    <Shell frame={frame} title={form.name} active="form" back={back} creating={creating} onCreating={setCreating}>
      <AppHeader title={form.name}>
        <HeadActions>
          <Menu label={t('prj.more')} icon="more" items={[{ id: 'copy', label: t('prj.form.copy'), icon: 'link', copy: back }]} onChoose={() => setCopied(copied + 1)} />
        </HeadActions>
      </AppHeader>
      {copied === 0 ? null : <Toast key={copied} message={t('prj.form.copied')} />}
      <Stack gap={6}>
        <Text tone="muted">{form.project}</Text>
        {isDone ? (
          <Stack gap={3}>
            <Callout tone="success" title={t('prj.form.sent')}>{t('prj.form.sentBody')}</Callout>
            <Row><Button variant="outlined" onPress={() => setAgain(true)}>{t('prj.form.another')}</Button></Row>
          </Stack>
        ) : form.open ? (
          <Form label={form.name} error={error} onSubmit={() => void submit()}>
            {form.intro === '' ? null : <Text>{form.intro}</Text>}
            {questions.map((question) => <Input key={question.field} form={form} question={question} value={answers[question.field]} onChange={(value) => setAnswers((old) => ({ ...old, [question.field]: value }))} />)}
            <Row><Button type="submit" variant="filled" disabled={busy || !isComplete(form.questions, answers)}>{t('prj.form.send')}</Button></Row>
          </Form>
        ) : <Callout tone="warning">{t('prj.form.closed')}</Callout>}
        {form.entries.length === 0 ? null : (
          <Section title={t('prj.form.mine')}>
            <List label={t('prj.form.mine')}>
              {form.entries.map((entry, at) => (
                <ListItem
                  key={`${entry.at}-${at}`}
                  title={entry.summary}
                  description={[entry.key, dateTime(entry.at, t)].filter(Boolean).join(' · ')}
                  to={form.inside && entry.key !== '' ? get(`/${entry.key.replace(/-\d+$/, '')}/issues/${entry.key}`) : undefined}
                  trailing={[{ kind: 'chip', tinted: true, label: entry.status, signal: SIGNALS[entry.category] ?? 'gray' }]}
                />
              ))}
            </List>
          </Section>
        )}
      </Stack>
    </Shell>
  )
}
