import { Menu, useState } from '@a-cloud/ui'
import { canEdit, type CalendarInfo } from '@/engine/model'
import { notifyError } from '@/host/notices'
import { useEnv, useTaskState } from '@/state/env'
import type { TaskActions } from '@/state/taskActions'
import { ListDialog, type Listing } from './TaskLists.tsx'

export function useSort(list: string) {
  const { prefs, t } = useEnv()
  const held = prefs.taskByDate ?? []
  const [isByDate, setByDate] = useState(held.includes(list))
  const choose = (byDate: boolean) => {
    setByDate(byDate)
    const others = (prefs.taskByDate ?? []).filter((one) => one !== list)
    prefs.update({ taskByDate: byDate ? [...others, list] : others }).catch(() => notifyError(t('cal.toast.failed')))
  }
  return { sort: isByDate ? ('date' as const) : ('manual' as const), choose }
}

type Props = { list: CalendarInfo; lists: readonly CalendarInfo[]; actions: TaskActions; sorting: ReturnType<typeof useSort> }

export function ListMenu({ list, lists, actions, sorting }: Props) {
  const { t, tasks: store } = useEnv()
  const { tasks } = useTaskState(store)
  const [listing, setListing] = useState<Listing | null>(null)
  const done = tasks.filter((task) => task.calendarId === list.id && task.doneAt !== null)
  const isOwn = list.owner === null
  const items = [
    ...(canEdit(list) && isOwn ? [{ id: 'edit', label: t('cal.tasks.editList') }] : []),
    { id: 'manual', label: t('cal.tasks.sort.manual'), checked: sorting.sort === 'manual', separator: true },
    { id: 'date', label: t('cal.tasks.sort.date'), checked: sorting.sort === 'date' },
    ...(canEdit(list) && done.length > 0 ? [{ id: 'clear', label: t('cal.tasks.clearDone'), separator: true }] : []),
    ...(isOwn && !list.isDefault ? [{ id: 'delete', label: t('cal.tasks.deleteList'), danger: true, separator: true }] : []),
  ]
  const choose = (id: string) => {
    if (id === 'manual' || id === 'date') sorting.choose(id === 'date')
    else if (id === 'clear') actions.clearDone(list.id)
    else if (id === 'edit' || id === 'delete') setListing({ what: id, list: list.id })
  }
  return (
    <>
      <Menu icon="more" label={t('cal.tasks.options', { list: list.name })} items={items} onChoose={choose} />
      <ListDialog listing={listing} lists={lists} onClose={() => setListing(null)} />
    </>
  )
}
