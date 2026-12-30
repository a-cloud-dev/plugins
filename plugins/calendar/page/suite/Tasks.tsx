import { Select, SidePanel, Stack, useState } from '@a-cloud/ui'
import { useEnv, useTaskState } from '@/state/env'
import { keyOf } from '@/state/taskTimes'
import { ListBlock, shownOf, type BoardProps } from './TaskBoard.tsx'
import { TaskLoading } from './TaskLoading.tsx'
import { currentOf } from './TaskPage.tsx'

type Props = Omit<BoardProps, 'isStarredOnly' | 'adding' | 'onAdd'> & { home: string; onClose: () => void }

export function Tasks({ home, onClose, ...props }: Props) {
  const { t, tasks: store } = useEnv()
  const { tasks } = useTaskState(store)
  const [picked, setPicked] = useState<string | null>(null)
  const [adding, setAdding] = useState<string | null>(null)
  const board = { ...props, isStarredOnly: false, adding, onAdd: setAdding }
  const shown = shownOf(board, tasks)
  const ofChosen = tasks.find((task) => keyOf(task) === props.chosen)?.calendarId ?? null
  const list = currentOf(shown, picked ?? ofChosen ?? home)
  return (
    <SidePanel label={t('cal.tasks')} onClose={onClose}>
      <Stack gap={2}>
        <TaskLoading />
        {list ? <ListBlock key={list.id} list={list} board={board} isAddable {...(shown.length > 1 ? { picker: <Select compact label={t('cal.tasks.list')} value={list.id} options={shown.map(({ id, name }) => ({ value: id, label: name.slice(0, 500) }))} onChange={setPicked} /> } : {})} /> : null}
      </Stack>
    </SidePanel>
  )
}
