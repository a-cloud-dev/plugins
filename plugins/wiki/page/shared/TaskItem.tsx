import { ListItem, useT } from '@a-cloud/ui'
import type { Act } from './act.ts'
import { asDay } from './clock.ts'
import { day } from './format.ts'
import type { TaskRow } from './types.ts'

export function TaskItem({ task, named = false, act }: { task: TaskRow; named?: boolean; act: Act }) {
  const t = useT()
  const late = !task.done && task.due !== null && task.due < asDay(new Date())
  const tick = () => void act.run('put', `/pages/${task.page}/tick`, { version: task.version, item: task.item, done: !task.done })
  return (
    <ListItem
      title={task.text || t('untitled')}
      description={`${task.title} · ${task.space}`}
      struck={task.done}
      trailing={[...(task.due === null ? [] : [{ kind: 'chip' as const, label: day(t, task.due), signal: late ? ('red' as const) : ('gray' as const) }]), ...(named && task.person ? [{ kind: 'avatar' as const, name: task.person.name }] : [])]}
      actions={task.editable ? [{ id: 'tick', icon: 'check', pressed: task.done, label: t(task.done ? 'tasks.reopen' : 'tasks.tick') }] : undefined}
      onAction={tick}
      to={`/pages/${task.page}`}
    />
  )
}
