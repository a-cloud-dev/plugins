import { Button, DateField, Dialog, Form, List, Menu, ProgressBar, Properties, Property, Row, Select, Stack, StatusChip, Text, TextField, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { Buttons } from './ask.tsx'
import { issueAddress } from './address.ts'
import { ListItem } from './fitting.tsx'
import { GOAL_STATES } from './goal-states.ts'
import { IssueSearch } from './issue-search.tsx'
import { dateOf, dateTime, useText } from './model.ts'
import type { GoalDetailData, GoalWork, Person } from './types.ts'

type GoalDetailsProps = { detail: GoalDetailData; people: Person[]; closed: string; onChange: (change: object, to?: string) => Promise<boolean> }

const projectOf = (key: string) => key.slice(0, key.lastIndexOf('-'))

function Report({ detail, onChange }: Pick<GoalDetailsProps, 'detail' | 'onChange'>) {
  const t = useText()
  const { goal, notes } = detail
  const [state, setState] = useState(goal.state)
  const [note, setNote] = useState('')
  const [writing, setWriting] = useState(false)
  const same = state === goal.state && note.trim() === ''
  const send = async () => {
    if (await onChange({ op: 'report', id: goal.id, state, note: note.trim() })) {
      setNote('')
      setWriting(false)
    }
  }
  return (
    <Stack gap={2}>
      <Row gap={2} align="between">
        <Text>{t('prj.goal.updates')}</Text>
        {goal.mayEdit && !writing ? <Button variant="text" onPress={() => setWriting(true)}>{t('prj.goal.report')}</Button> : null}
      </Row>
      {writing ? (
        <Form onSubmit={() => void send()}>
          <TextField label={t('prj.goal.note')} multiline autoFocus maxLength={2000} value={note} onChange={setNote} />
          <Row gap={2} align="between">
            <Select compact label={t('prj.goal.status')} value={state} options={Object.keys(GOAL_STATES).map((id) => ({ value: id, label: t(`prj.goal.state.${id}`) }))} onChange={setState} />
            <Button type="submit" variant="filled" disabled={same}>{t('prj.goal.report')}</Button>
          </Row>
        </Form>
      ) : null}
      {notes.length === 0 ? null : (
        <List label={t('prj.goal.updates')}>
          {notes.map((entry) => (
            <ListItem key={entry.id} title={entry.note === '' ? t(`prj.goal.state.${entry.state}`) : entry.note.slice(0, 500)} description={`${entry.userName ?? t('prj.deletedUser')} · ${dateTime(entry.at, t)}`} trailing={[{ kind: 'chip', label: t(`prj.goal.state.${entry.state}`), signal: GOAL_STATES[entry.state] ?? 'gray' }]} />
          ))}
        </List>
      )}
    </Stack>
  )
}

function Work({ detail, onChange }: Pick<GoalDetailsProps, 'detail' | 'onChange'>) {
  const t = useText()
  const visit = useTurn()
  const [adding, setAdding] = useState(false)
  const [key, setKey] = useState('')
  const { goal, work } = detail
  const add = async () => {
    if (!(await onChange({ op: 'link', id: goal.id, issue: key }))) return
    setKey('')
    setAdding(false)
  }
  const progress = (item: GoalWork) => t('prj.release.progress', { done: item.done, total: item.total })
  return (
    <Stack gap={2}>
      <Row gap={2} align="between">
        <Text>{t('prj.goal.work')}</Text>
        {goal.mayEdit && !adding ? <Button variant="text" onPress={() => setAdding(true)}>{t('prj.goal.link')}</Button> : null}
      </Row>
      {goal.total === 0 ? null : <ProgressBar value={goal.done / goal.total} label={t('prj.release.progress', { done: goal.done, total: goal.total })} />}
      {work.length === 0 && !adding ? <Text tone="muted">{t('prj.goal.noWork')}</Text> : null}
      {work.length === 0 ? null : (
        <List label={t('prj.goal.work')}>
          {work.map((item) => (
            <ListItem
              key={item.id}
              title={item.summary.slice(0, 500)}
              struck={item.resolved}
              leading={[{ kind: 'text', text: item.key, tone: 'muted' }]}
              trailing={[{ kind: 'progress', value: item.done / item.total, label: progress(item) }]}
              onPress={() => void visit('get', issueAddress(projectOf(item.key), item.key))}
              actions={goal.mayEdit ? [{ id: 'unlink', icon: 'close', label: `${t('prj.goal.unlink')}: ${item.key}` }] : undefined}
              onAction={() => void onChange({ op: 'unlink', id: goal.id, issueId: item.id })}
            />
          ))}
        </List>
      )}
      {adding ? (
        <Form onSubmit={() => void add()}>
          <IssueSearch label={t('prj.goal.issue')} value="" without="" onChange={setKey} />
          <Buttons label={t('prj.goal.link')} disabled={key === ''} onClose={() => setAdding(false)} />
        </Form>
      ) : null}
    </Stack>
  )
}

export function GoalDetails({ detail, people, closed, onChange }: GoalDetailsProps) {
  const t = useText()
  const [asking, setAsking] = useState(false)
  const [describing, setDescribing] = useState(false)
  const { goal } = detail
  const edit = (change: object) => void onChange({ op: 'edit', id: goal.id, ...change })
  const owners = [{ value: '', label: t('prj.unassigned') }, ...people.map((person) => ({ value: person.id, label: person.name }))]
  if (goal.ownerId !== null && !owners.some((owner) => owner.value === goal.ownerId)) owners.push({ value: goal.ownerId, label: goal.ownerName ?? t('prj.deletedUser') })
  return (
    <Stack gap={4}>
      <Row gap={2} align="between">
        <StatusChip label={t(`prj.goal.state.${goal.state}`)} signal={GOAL_STATES[goal.state] ?? 'gray'} />
        {goal.mayEdit ? <Menu label={t('prj.more')} icon="more" items={[{ id: 'why', icon: 'edit', label: t('prj.goal.why') }, { id: 'delete', icon: 'trash', label: t('prj.delete'), danger: true }]} onChoose={(id) => (id === 'why' ? setDescribing(true) : setAsking(true))} /> : null}
      </Row>
      {goal.mayEdit ? <TextField label={t('prj.goal.name')} maxLength={200} value={goal.name} onCommit={(name) => edit({ name })} /> : <Text size="large">{goal.name}</Text>}
      {goal.mayEdit && (describing || goal.description !== '') ? <TextField label={t('prj.goal.why')} multiline autoFocus={describing} maxLength={4000} value={goal.description} onCommit={(description) => edit({ description })} /> : goal.description === '' ? null : <Text>{goal.description}</Text>}
      <Properties label={goal.name}>
        <Property label={t('prj.goal.owner')}>
          {goal.mayEdit ? <Select search label={t('prj.goal.owner')} value={goal.ownerId ?? ''} options={owners} onChange={(owner) => edit({ ownerId: owner === '' ? null : owner })} /> : <Text>{goal.ownerName ?? '—'}</Text>}
        </Property>
        <Property label={t('prj.goal.due')}>
          {goal.mayEdit ? <DateField label={t('prj.goal.due')} value={goal.dueDate ?? ''} onChange={(due) => edit({ dueDate: due === '' ? null : due })} /> : <Text>{goal.dueDate === null ? '—' : dateOf(goal.dueDate, t)}</Text>}
        </Property>
      </Properties>
      <Work detail={detail} onChange={onChange} />
      <Report key={goal.state} detail={detail} onChange={onChange} />
      <Dialog title={`${t('prj.delete')}: ${goal.name.slice(0, 80)}`} open={asking} onClose={() => setAsking(false)}>
        <Buttons label={t('prj.delete')} danger onYes={() => { setAsking(false); void onChange({ op: 'delete', id: goal.id }, closed) }} onClose={() => setAsking(false)} />
      </Dialog>
    </Stack>
  )
}
