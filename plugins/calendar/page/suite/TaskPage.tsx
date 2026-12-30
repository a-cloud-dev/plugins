import { AppHeader, NavAction, NavItem, NavSection, Stack, Tabs, type ComponentProps } from '@a-cloud/ui'
import { canEdit, type CalendarInfo } from '@/engine/model'
import { useEnv, useTaskState } from '@/state/env'
import type { Signal } from '@/theme/signal'
import { signalFor } from '@/ui/palette'
import { hexOf } from './colours.ts'
import { ListBlock, shownOf, TaskBoard, type BoardProps } from './TaskBoard.tsx'
import { useLists, type Listing } from './TaskLists.tsx'
import { TaskLoading } from './TaskLoading.tsx'

type Items = NonNullable<ComponentProps<'NavItem'>['menu']>

type NavProps = {
  lists: readonly CalendarInfo[]
  signals: ReadonlyMap<string, Signal>
  isStarredOnly: boolean
  onFilter: (isStarredOnly: boolean) => void
  onShow: (id: string, isShown: boolean) => void
  onPaint: (list: CalendarInfo, color: string) => void
  onList: (listing: Listing) => void
  onAddTask: (() => void) | null
}

export function TaskNav({ lists, signals, isStarredOnly, onFilter, onShow, onPaint, onList, onAddTask }: NavProps) {
  const { t } = useEnv()
  const { order } = useLists()
  const own = lists.filter((list) => list.owner === null)
  const menuOf = (list: CalendarInfo): Items => [
    ...(canEdit(list) && list.owner === null ? [{ id: 'edit', label: t('cal.tasks.editList'), icon: 'edit' as const }] : []),
    ...(lists.length > 1 ? [{ id: 'up', label: t('cal.tasks.listUp'), icon: 'arrow-left' as const }, { id: 'down', label: t('cal.tasks.listDown'), icon: 'arrow-right' as const }] : []),
    ...(own.includes(list) && !list.isDefault ? [{ id: 'delete', label: t('cal.tasks.deleteList'), icon: 'trash' as const, danger: true }] : []),
  ]
  const choose = (list: CalendarInfo) => (id: string) => {
    if (id === 'up' || id === 'down') void order(lists, list.id, id === 'up' ? -1 : 1)
    else if (id === 'edit' || id === 'delete') onList({ what: id, list: list.id })
    else if (id.startsWith('colour:')) onPaint(list, hexOf(id.slice(7)) ?? signalFor(list.color))
  }
  return (
    <>
      {onAddTask ? <NavAction label={t('cal.tasks.add')} icon="plus" onPress={onAddTask} /> : null}
      <NavSection title={t('cal.tasks.show')}>
        <NavItem label={t('cal.tasks.all')} icon="checklist" active={!isStarredOnly} onPress={() => onFilter(false)} />
        <NavItem label={t('cal.tasks.starred')} icon="star" active={isStarredOnly} onPress={() => onFilter(true)} />
      </NavSection>
      <NavSection title={t('cal.tasks.lists')} action={t('cal.tasks.newList')} onAction={() => onList({ what: 'create', list: null })}>
        {lists.map((list) => (
          <NavItem key={list.id} label={list.name.slice(0, 500)} signal={signals.get(list.id) ?? 'blue'} pressed={list.isVisible} menu={menuOf(list)} onPress={() => onShow(list.id, !list.isVisible)} onChoose={choose(list)} />
        ))}
      </NavSection>
    </>
  )
}

type PageProps = BoardProps & { isNarrow: boolean; current: string | null; onCurrent: (list: string) => void }

export function currentOf(lists: readonly CalendarInfo[], current: string | null): CalendarInfo | null {
  return lists.find((list) => list.id === current) ?? lists[0] ?? null
}

export function TaskPageBody({ isNarrow, current, onCurrent, ...board }: PageProps) {
  const { t, tasks: store } = useEnv()
  const { tasks } = useTaskState(store)
  const shown = shownOf(board, tasks)
  const list = currentOf(shown, current)
  const isOneList = isNarrow && !board.isStarredOnly
  return (
    <>
      {isNarrow ? null : <AppHeader title={t('cal.tasks')} />}
      <Stack gap={3}>
        <TaskLoading />
        {isOneList && list ? <ListBlock key={list.id} list={list} board={board} isAddable={false} {...(shown.length > 1 ? { picker: <Tabs label={t('cal.tasks.lists')} items={shown.map(({ id, name }) => ({ id, label: name.slice(0, 500) }))} active={list.id} onChange={onCurrent} /> } : {})} /> : <TaskBoard {...board} columns={!isNarrow} />}
      </Stack>
    </>
  )
}

export const canAdd = (list: CalendarInfo | null): boolean => list !== null && canEdit(list)
