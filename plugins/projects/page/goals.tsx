import { Button, Callout, DateField, Dialog, Empty, Form, List, Row, Select, SidePanel, Spacer, Stack, TextField, ToggleChip, useState, type Mark } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { Buttons } from './ask.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { ListItem } from './fitting.tsx'
import { get, post } from './generated.ts'
import { GoalDetails } from './goal.tsx'
import { GOAL_STATES } from './goal-states.ts'
import { goalsAddress } from './address.ts'
import { dateOf, useText } from './model.ts'
import { useEpics } from './picks.ts'
import { Shell } from './shell.tsx'
import type { Frame, GoalDetailData, GoalView, Person } from './types.ts'

type GoalsProps = { frame: Frame; goals: GoalView[]; closed: boolean; detail?: GoalDetailData | null; people: Person[] }

const NEW = { name: '', due: '', epic: '' }

export function Goals({ frame, goals, closed, detail, people }: GoalsProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [adding, setAdding] = useState(false)
  const [draft, setDraft] = useState(NEW)
  const epics = useEpics(adding)
  const base = goalsAddress(closed)
  const back = goalsAddress(closed, detail?.goal.id)
  const change = (asked: object, to: string = back) => act('post', post('/goals'), { change: asked, back: to })
  const add = async () => {
    if (await change({ op: 'add', name: draft.name.trim(), dueDate: draft.due || null, issue: draft.epic || null })) {
      setAdding(false)
      setDraft(NEW)
    }
  }
  const words = (goal: GoalView) => [goal.ownerName ?? '', goal.dueDate === null ? '' : t('prj.release.due', { date: dateOf(goal.dueDate, t) })].filter(Boolean).join(' · ')
  const trailing = (goal: GoalView): Mark[] => [
    ...(goal.total === 0 ? [] : [{ kind: 'progress', value: goal.done / goal.total, label: t('prj.release.progress', { done: goal.done, total: goal.total }) } as const]),
    { kind: 'chip', label: t(`prj.goal.state.${goal.state}`), signal: GOAL_STATES[goal.state] ?? 'gray' },
  ]
  return (
    <Shell frame={frame} title={t('prj.nav.goals')} active="goals" back={back} creating={creating} onCreating={setCreating}>
      <Stack gap={4}>
        <Row gap={2} wrap>
          <ToggleChip label={t('prj.goal.closed')} pressed={closed} onChange={(next) => void visit('get', goalsAddress(next))} />
          <Spacer />
          <Button variant="filled" onPress={() => setAdding(true)}>{t('prj.goal.new')}</Button>
        </Row>
        {error === '' || adding ? null : <Callout tone="danger">{error}</Callout>}
        {goals.length === 0 ? (
          <Empty icon="flag" title={t('prj.goal.empty')} body={t('prj.goal.emptyBody')} />
        ) : (
          <List label={t('prj.nav.goals')}>
            {goals.map((goal) => (
              <ListItem key={goal.id} title={goal.name} selected={goal.id === detail?.goal.id} {...(words(goal) === '' ? {} : { description: words(goal) })} trailing={trailing(goal)} onPress={() => void visit('get', goalsAddress(closed, goal.id))} />
            ))}
          </List>
        )}
      </Stack>
      <Dialog title={t('prj.goal.new')} open={adding} onClose={() => setAdding(false)}>
        <Form error={error} onSubmit={() => void add()}>
          <TextField label={t('prj.goal.name')} required maxLength={200} hint={t('prj.goal.seen')} value={draft.name} onChange={(name) => setDraft({ ...draft, name })} />
          <DateField label={t('prj.goal.due')} value={draft.due} onChange={(due) => setDraft({ ...draft, due })} />
          {epics.length > 0 ? <Select label={t('prj.goal.epic')} search value={draft.epic} options={[{ value: '', label: t('prj.goal.noEpic') }, ...epics.map(({ key, summary }) => ({ value: key, label: `${key} ${summary}`.slice(0, 500) }))]} onChange={(epic) => setDraft({ ...draft, epic })} /> : null}
          <Buttons label={t('prj.create')} disabled={draft.name.trim() === ''} onClose={() => setAdding(false)} />
        </Form>
      </Dialog>
      {detail ? (
        <SidePanel linked label={detail.goal.name} onClose={() => void visit('get', get(base))}>
          <GoalDetails key={detail.goal.id} detail={detail} people={people} onChange={change} closed={base} />
        </SidePanel>
      ) : null}
    </Shell>
  )
}
