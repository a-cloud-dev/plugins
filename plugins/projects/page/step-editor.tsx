import { Button, Form, MultiSelectField, Row, Select, Stack, Text, TextField, useState } from '@a-cloud/ui'
import { useText } from './model.ts'
import { ActionRow, COMPUTED, WORDS } from './rule-action.tsx'
import { RuleFits } from './rule-fits.tsx'
import { IN_A_STEP, isWhole, WRITTEN } from './rules.ts'
import { Shapes } from './step-shapes.tsx'
import type { Config, Gate, Person, RuleAction } from './types.ts'

const WHO = ['member', 'assignee', 'reporter', 'people', 'admin']
const EXCEPT = ['', 'reporter', 'assignee', 'mover']
const ASSIGN = ['', 'me', 'reporter', 'nobody']
const MOST = 10
export const NEEDS = ['assignee', 'description', 'labels', 'parent', 'points', 'dueDate', 'originalEstimate', 'components', 'fixVersions', 'comment', 'worklog', 'children']
export const OPEN: Gate = { who: 'member', people: [], except: '', query: '', told: '', needs: [], shapes: [], assign: '', actions: [] }

export const assignKey = (id: string) => `prj.step.assign.${id === '' ? 'same' : id}`

type Option = { value: string; label: string }
type EditorProps = { title: string; start: Gate | null; projectKey: string; config: Config; people: Person[]; needs: Option[]; onSave: (gate: Gate) => Promise<boolean>; onClose: () => void }

export function StepEditor({ title, start, projectKey, config, people, needs, onSave, onClose }: EditorProps) {
  const t = useText()
  const [gate, setGate] = useState<Gate>({ ...OPEN, ...start })
  const [busy, setBusy] = useState(false)
  const set = (changes: Partial<Gate>) => setGate((old) => ({ ...old, ...changes }))
  const put = (at: number, action?: RuleAction) => set({ actions: gate.actions.flatMap((one, index) => (index === at ? (action ? [action] : []) : [one])) })
  const isReady = gate.actions.every(isWhole) && (gate.who !== 'people' || gate.people.length > 0) && gate.shapes.every(({ pattern }) => pattern.trim() !== '')
  const submit = async () => {
    setBusy(true)
    if (!(await onSave(gate))) setBusy(false)
  }
  return (
    <Form label={title} onSubmit={() => void submit()}>
      <Stack gap={3}>
        <Text>{title}</Text>
        <Select label={t('prj.step.who')} value={gate.who} options={WHO.map((id) => ({ value: id, label: t(`prj.step.who.${id}`) }))} onChange={(who) => set({ who, people: [] })} />
        {gate.who === 'people' ? <MultiSelectField label={t('prj.step.people')} values={gate.people} options={people.map(({ id, name }) => ({ value: id, label: name }))} onChange={(chosen) => set({ people: chosen })} /> : null}
        <Select label={t('prj.step.except')} value={gate.except} options={EXCEPT.map((id) => ({ value: id, label: t(`prj.step.except.${id === '' ? 'none' : id}`) }))} onChange={(except) => set({ except })} />
        <TextField label={t('prj.rule.onlyIf')} placeholder={'priority >= High AND status was "In Review"'} hint={t('prj.step.queryHint')} maxLength={1000} value={gate.query} onChange={(query) => set({ query })} />
        {gate.query.trim() === '' ? null : <RuleFits projectKey={projectKey} query={gate.query} />}
        <Shapes shapes={gate.shapes} fields={config.fields} onChange={(shapes) => set({ shapes })} />
        {gate.query.trim() === '' && gate.shapes.length === 0 ? null : <TextField label={t('prj.step.told')} maxLength={200} value={gate.told} onChange={(told) => set({ told })} />}
        <MultiSelectField label={t('prj.step.need')} values={gate.needs} options={needs} onChange={(values) => set({ needs: values })} />
        <Select label={t('prj.step.assign')} value={gate.assign} options={ASSIGN.map((id) => ({ value: id, label: t(assignKey(id)) }))} onChange={(assign) => set({ assign })} />
        {gate.actions.map((action, at) => <ActionRow key={at} kinds={IN_A_STEP} config={config} people={people} servers={[]} action={action} onChange={(next) => put(at, next)} onDrop={() => put(at)} />)}
        {gate.actions.some((one) => WRITTEN.includes(one.kind)) ? <Text tone="muted" size="small">{t('prj.rule.words', { list: WORDS, more: COMPUTED })}</Text> : null}
        <Row><Button variant="text" disabled={gate.actions.length >= MOST} onPress={() => set({ actions: [...gate.actions, { kind: 'label', argument: '' }] })}>{t('prj.rule.addAction')}</Button></Row>
        <Row gap={2}>
          <Button type="submit" variant="filled" disabled={busy || !isReady}>{t('prj.save')}</Button>
          <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
        </Row>
      </Stack>
    </Form>
  )
}
