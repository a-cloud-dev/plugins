import { AppHeader, Empty, List, Row, Select, useT, useVisit } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { named } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { TaskItem } from '../shared/TaskItem.tsx'
import type { FrameData, Person, TaskRow } from '../shared/types.ts'

type Filter = { who: string; space: string; done: string }
export type TasksData = { frame: FrameData; filter: Filter; tasks: TaskRow[]; people: Person[] }

export function Tasks({ frame, filter, tasks, people }: TasksData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const change = (changes: Partial<Filter>) => {
    const set = Object.entries({ ...filter, ...changes }).filter(([, value]) => value !== '')
    void visit('get', `/tasks?${set.map(([key, value]) => `${key}=${encodeURIComponent(value)}`).join('&')}`)
  }
  const mine = filter.who === ''
  const spaces = frame.spaces.map((space) => ({ value: space.key, label: named(space.emoji, space.name) }))
  return (
    <Frame title={t('nav.tasks')} frame={frame} at="tasks" act={act}>
      <AppHeader title={t('nav.tasks')} />
      <Row gap={2} wrap>
        <Select label={t('tasks.state')} compact value={filter.done} onChange={(done) => change({ done })} options={[{ value: '', label: t('tasks.open') }, { value: 'yes', label: t('tasks.done') }]} />
        <Select label={t('tasks.who')} compact value={filter.who} onChange={(who) => change({ who })} options={[{ value: '', label: t('tasks.mine') }, { value: 'all', label: t('tasks.all') }, ...people.map(({ id, name }) => ({ value: id, label: name }))]} />
        <Select label={t('nav.space')} compact value={filter.space} onChange={(space) => change({ space })} options={[{ value: '', label: t('search.space.all') }, ...spaces]} />
      </Row>
      {tasks.length === 0 ? (
        <Empty icon="checklist" title={t(filter.done === '' ? 'tasks.empty' : 'tasks.none')} body={filter.done === '' && mine ? t('tasks.empty.body') : undefined} />
      ) : (
        <List label={t('nav.tasks')}>
          {tasks.map((task) => (
            <TaskItem key={task.id} task={task} named={!mine} act={act} />
          ))}
        </List>
      )}
    </Frame>
  )
}
