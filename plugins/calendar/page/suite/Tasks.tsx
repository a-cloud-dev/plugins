import { SidePanel, Stack, useState } from '@a-cloud/ui'
import { useEnv } from '@/state/env'
import type { TaskSort } from '@/state/taskTree'
import { TaskBoard, type BoardProps } from './TaskBoard.tsx'
import { AddTask, SortSelect, TaskLoading } from './TaskTools.tsx'

type Props = Omit<BoardProps, 'sort' | 'isStarredOnly'> & Omit<Parameters<typeof AddTask>[0], 'lists' | 'actions'> & { onClose: () => void }

export function Tasks(props: Props) {
  const { t } = useEnv()
  const [sort, setSort] = useState<TaskSort>('manual')
  return (
    <SidePanel label={t('cal.tasks')} onClose={props.onClose}>
      <Stack gap={4}>
        <AddTask lists={props.lists} home={props.home} typed={props.typed} actions={props.actions} parse={props.parse} onType={props.onType} />
        <SortSelect sort={sort} onSort={setSort} />
        <TaskLoading />
        <TaskBoard {...props} sort={sort} isStarredOnly={false} />
      </Stack>
    </SidePanel>
  )
}
