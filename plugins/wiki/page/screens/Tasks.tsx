import { AppHeader, Button, Empty, List, Row, Select, useT, useVisit } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { asDay } from '../shared/clock.ts'
import { named } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { TaskItem } from '../shared/TaskItem.tsx'
import type { FrameData, Person, TaskRow } from '../shared/types.ts'

type Filter = { who: string; space: string; done: string; label: string; author: string; due: string; day: string; most: string; below: string }

const DUE = ['late', 'today', 'week', 'none']
export type TasksData = { frame: FrameData; filter: Filter; tasks: TaskRow[]; more: boolean; people: Person[]; authors: Person[]; labels: string[] }

export function Tasks({ frame, filter, tasks, more, people, authors, labels }: TasksData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const change = (changes: Partial<Filter>) => {
    const next = { ...filter, most: '', ...changes }
    const set = Object.entries({ ...next, day: next.due === '' ? '' : asDay(new Date()) }).filter(([, value]) => value !== '')
    void visit('get', `/tasks?${set.map(([key, value]) => `${key}=${encodeURIComponent(value)}`).join('&')}`)
  }
  const mine = filter.who === ''
  const narrow = [filter.space, filter.label, filter.author, filter.due].some((value) => value !== '')
  const spaces = frame.spaces.map((space) => ({ value: space.key, label: named(space.emoji, space.name) }))
  return (
    <Frame title={t('nav.tasks')} frame={frame} at="tasks" act={act}>
      <AppHeader title={t('nav.tasks')} />
      <Row gap={2} wrap>
        <Select label={t('tasks.state')} compact value={filter.done} onChange={(done) => change({ done })} options={[{ value: '', label: t('tasks.open') }, { value: 'yes', label: t('tasks.done') }]} />
        <Select label={t('tasks.who')} compact value={filter.who} onChange={(who) => change({ who })} options={[{ value: '', label: t('tasks.mine') }, { value: 'all', label: t('tasks.all') }, ...people.map(({ id, name }) => ({ value: id, label: name }))]} />
        <Select label={t('nav.space')} compact value={filter.space} onChange={(space) => change({ space })} options={[{ value: '', label: t('search.space.all') }, ...spaces]} />
        <Select label={t('tasks.due')} compact value={filter.due} onChange={(due) => change({ due })} options={[{ value: '', label: t('tasks.due.all') }, ...DUE.map((value) => ({ value, label: t(`tasks.due.${value}`) }))]} />
        {labels.length === 0 ? null : <Select label={t('labels')} compact value={filter.label} onChange={(label) => change({ label })} options={[{ value: '', label: t('search.label.all') }, ...labels.map((value) => ({ value, label: value }))]} />}
        {authors.length < 2 && filter.author === '' ? null : <Select label={t('tasks.author')} compact value={filter.author} onChange={(author) => change({ author })} options={[{ value: '', label: t('tasks.author.all') }, ...authors.map(({ id, name }) => ({ value: id, label: name }))]} />}
      </Row>
      {tasks.length === 0 ? (
        <Empty icon="checklist" title={t(narrow ? 'tasks.filtered' : filter.done === '' ? 'tasks.empty' : 'tasks.none')} body={!narrow && filter.done === '' && mine ? t('tasks.empty.body') : undefined} />
      ) : (
        <List label={t('nav.tasks')}>
          {tasks.map((task) => (
            <TaskItem key={task.id} task={task} named={!mine} act={act} />
          ))}
        </List>
      )}
      {more ? (
        <Row gap={2}>
          <Button onPress={() => change({ most: String(tasks.length + 200) })}>{t('search.more')}</Button>
        </Row>
      ) : null}
    </Frame>
  )
}
