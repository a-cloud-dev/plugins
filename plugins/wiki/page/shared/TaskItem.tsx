import { ListItem, useFormat, useT } from '@a-cloud/ui'
import type { Act } from './act.ts'
import { asDay } from './clock.ts'
import type { TaskRow } from './types.ts'

export function TaskItem({ task, named = false, act }: { task: TaskRow; named?: boolean; act: Act }) {
  const t = useT()
  const { when } = useFormat()
  const late = !task.done && task.due !== null && task.due < asDay(new Date())
  const tick = () => void act.run('put', `/pages/${task.page}/tick`, { version: task.version, item: task.item, done: !task.done })
  return (
    <ListItem
      title={task.text || t('untitled')}
      description={`${task.title} · ${task.space}`}
      struck={task.done}
      trailing={[...(task.due === null ? [] : [{ kind: 'chip' as const, label: when(task.due, 'date'), signal: late ? ('red' as const) : ('gray' as const) }]), ...(named && task.person ? [{ kind: 'avatar' as const, name: task.person.name }] : [])]}
      checked={task.editable ? task.done : undefined}
      onCheck={tick}
      to={`/pages/${task.page}`}
    />
  )
}
