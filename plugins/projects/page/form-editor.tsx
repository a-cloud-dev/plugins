import { Button, Checkbox, Form, Menu, Row, Section, Select, Stack, Switch, Text, TextField, useState } from '@a-cloud/ui'
import { ordered, WhenPart } from './form-when.tsx'
import { usualType, useText } from './model.ts'
import type { Config, FormView, Question } from './types.ts'
import { isChanged, useDraft, useUnsaved } from './unsaved.ts'

export type FormDraft = Omit<FormView, 'id' | 'entries'> & { id?: number }

export const PLAIN: Record<string, string> = { summary: 'prj.field.summary', description: 'prj.description', priority: 'prj.field.priority', dueDate: 'prj.field.dueDate', component: 'prj.form.component', files: 'prj.attachments' }

export function startOf(config: Config): FormDraft {
  const type = usualType(config.types)
  return { name: '', intro: '', typeId: type?.id ?? 0, label: '', everyone: false, open: true, questions: [{ field: 'summary', title: '', needed: true }, { field: 'description', title: '', needed: false }] }
}

export function moved(questions: Question[], at: number, by: number): Question[] {
  const next = [...questions]
  const [one] = next.splice(at, 1)
  next.splice(at + by, 0, one!)
  return next
}

type EditorProps = { place: string; start: FormDraft; config: Config; error: string; onSave: (form: FormDraft) => Promise<boolean>; onClose: () => void }

export function FormEditor({ place, start, config, error, onSave, onClose: onLeave }: EditorProps) {
  const t = useText()
  const { draft, set: keep, forget } = useDraft(place, start)
  const [busy, setBusy] = useState(false)
  useUnsaved('editor', isChanged(draft, start))
  const set = (changes: Partial<FormDraft>) => keep({ ...changes, questions: ordered(changes.questions ?? draft.questions) })
  const onClose = () => {
    forget()
    onLeave()
  }
  const { questions } = draft
  const own = config.fields.filter((field) => field.kind !== 'user' && field.kind !== 'people').map((field) => ({ value: `own:${field.id}`, label: field.name }))
  const askable = [...Object.entries(PLAIN).map(([value, key]) => ({ value, label: t(key) })), ...own]
  const nameOf = (field: string) => askable.find((one) => one.value === field)?.label ?? t('prj.form.gone')
  const left = askable.filter((one) => questions.every(({ field }) => field !== one.value))
  const put = (at: number, changes: Partial<Question>) => set({ questions: questions.map((one, index) => (index === at ? { ...one, ...changes } : one)) })
  const submit = async () => {
    setBusy(true)
    if (await onSave({ ...draft, questions: ordered(questions).filter(({ field }) => askable.some((one) => one.value === field)) })) onClose()
    else setBusy(false)
  }
  return (
    <Form label={t(draft.id === undefined ? 'prj.form.new' : 'prj.form.change')} error={error} onSubmit={() => void submit()}>
      <Stack gap={4}>
        <TextField label={t('prj.form.name')} required autoFocus maxLength={100} value={draft.name} onChange={(name) => set({ name })} />
        <TextField label={t('prj.form.intro')} multiline maxLength={2000} value={draft.intro} onChange={(intro) => set({ intro })} />
        <Row gap={2} wrap>
          <Select label={t('prj.form.type')} value={String(draft.typeId)} options={config.types.filter((type) => type.level < 2).map((type) => ({ value: String(type.id), label: type.name }))} onChange={(type) => set({ typeId: Number(type) })} />
          <TextField label={t('prj.form.label')} maxLength={50} value={draft.label} onChange={(label) => set({ label })} />
        </Row>
        <Section title={t('prj.form.questions')}>
          <Stack gap={3}>
            {questions.map((question, at) => {
              const { field, title, needed } = question
              const name = nameOf(field)
              return (
                <Stack key={field} gap={1}>
                  <Row gap={2} wrap>
                    <TextField label={name} placeholder={t('prj.form.wording')} maxLength={200} value={title} onChange={(next) => put(at, { title: next })} />
                    <Checkbox label={t('prj.form.isNeeded')} checked={needed} disabled={field === 'summary'} onChange={(on) => put(at, { needed: on })} />
                    <Menu
                      label={`${t('prj.more')}: ${name}`}
                      icon="more"
                      items={[
                        { id: 'up', label: t('prj.form.up'), disabled: at === 0 },
                        { id: 'down', label: t('prj.form.down'), disabled: at === questions.length - 1 },
                        { id: 'drop', label: t('prj.delete'), icon: 'trash', danger: true, disabled: field === 'summary' },
                      ]}
                      onChoose={(id) => set({ questions: id === 'drop' ? questions.filter((one) => one.field !== field) : moved(questions, at, id === 'up' ? -1 : 1) })}
                    />
                  </Row>
                  <WhenPart question={question} before={questions.slice(0, at)} config={config} nameOf={nameOf} onChange={(when) => put(at, { when })} />
                </Stack>
              )
            })}
            {left.length === 0 ? null : <Row><Select compact label={t('prj.form.ask')} value="" options={[{ value: '', label: t('prj.form.ask') }, ...left]} onChange={(field) => { if (field !== '') set({ questions: [...questions, { field, title: '', needed: false }] }) }} /></Row>}
          </Stack>
        </Section>
        <Switch label={t('prj.form.everyone')} checked={draft.everyone} onChange={(everyone) => set({ everyone })} />
        {draft.everyone ? <Text tone="muted" size="small">{t('prj.form.everyoneHint')}</Text> : null}
        <Switch label={t('prj.form.open')} checked={draft.open} onChange={(open) => set({ open })} />
        <Row gap={2}>
          <Button type="submit" variant="filled" disabled={busy || draft.name.trim() === ''}>{t('prj.save')}</Button>
          <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
        </Row>
      </Stack>
    </Form>
  )
}
