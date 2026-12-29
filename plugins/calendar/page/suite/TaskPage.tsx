import { AppHeader, Dialog, Form, NavItem, NavSection, Row, Stack, Text, TextField, useState, type ComponentProps } from '@a-cloud/ui'
import { calendarsApi } from '@/data/calendars'
import { listsApi } from '@/data/tasks'
import { canEdit, type CalendarInfo } from '@/engine/model'
import { useEnv } from '@/state/env'
import type { TaskSort } from '@/state/taskTree'
import type { Signal } from '@/theme/signal'
import { signalFor } from '@/ui/palette'
import { Buttons, ColourSelect, useRequest } from './CalendarForms.tsx'
import { freeColour, hexOf } from './colours.ts'
import { TaskBoard, type BoardProps } from './TaskBoard.tsx'
import { AddTask, SortSelect, TaskLoading } from './TaskTools.tsx'

export type Listing = { what: 'create' | 'edit' | 'delete'; list: string | null }

const LONGEST_NAME = 200

export function useLists() {
  const { tasks: store, prefs } = useEnv()
  const reload = async () => store.setLists(await listsApi.list())
  const order = async (lists: readonly CalendarInfo[], id: string, step: number) => {
    const ids = lists.map((list) => list.id)
    const at = ids.indexOf(id)
    const to = Math.min(ids.length - 1, Math.max(0, at + step))
    ids.splice(to, 0, ...ids.splice(at, 1))
    store.setLists(ids.flatMap((one) => lists.filter((list) => list.id === one)))
    await prefs.update({ taskLists: ids })
  }
  return { reload, order }
}

function ListForm({ list, lists, onClose }: { list: CalendarInfo | null; lists: readonly CalendarInfo[]; onClose: () => void }) {
  const { t } = useEnv()
  const { reload } = useLists()
  const request = useRequest({ reload, onClose })
  const [name, setName] = useState(list?.name ?? '')
  const [color, setColor] = useState(list?.color ?? freeColour(lists))
  const save = () => request.run(() => (list ? calendarsApi.update(list.id, { name: name.trim(), color }) : listsApi.create({ name: name.trim(), color })))
  return (
    <Dialog title={t(list ? 'cal.tasks.editList' : 'cal.tasks.newList')} open onClose={onClose}>
      <Form label={t(list ? 'cal.tasks.editList' : 'cal.tasks.newList')} onSubmit={() => void save()}>
        <Stack gap={3}>
          <TextField autoFocus label={t('cal.tasks.listName')} value={name} maxLength={LONGEST_NAME} onChange={setName} />
          <ColourSelect value={color} onChange={setColor} />
          {request.isFailed ? <Text tone="danger">{t('cal.toast.failed')}</Text> : null}
          <Buttons label={t('cal.tasks.save')} isReady={name.trim() !== '' && !request.isBusy} onClose={onClose} />
        </Stack>
      </Form>
    </Dialog>
  )
}

function ListGone({ list, onClose }: { list: CalendarInfo; onClose: () => void }) {
  const { t, tasks: store } = useEnv()
  const { reload } = useLists()
  const request = useRequest({ reload: async () => { await reload(); await store.load() }, onClose })
  return (
    <Dialog title={t('cal.tasks.deleteList')} open onClose={onClose}>
      <Stack gap={3}>
        <Text>{t('cal.tasks.deleteList.ask', { name: list.name })}</Text>
        {request.isFailed ? <Text tone="danger">{t('cal.toast.failed')}</Text> : null}
        <Buttons label={t('cal.tasks.deleteList')} variant="filled" isReady={!request.isBusy} onClose={onClose} onPress={() => void request.run(() => calendarsApi.remove(list.id))} />
      </Stack>
    </Dialog>
  )
}

export function ListDialog({ listing, lists, onClose }: { listing: Listing | null; lists: readonly CalendarInfo[]; onClose: () => void }) {
  if (!listing) return null
  const list = lists.find((one) => one.id === listing.list) ?? null
  if (listing.what === 'create') return <ListForm list={null} lists={lists} onClose={onClose} />
  if (!list) return null
  return listing.what === 'edit' ? <ListForm list={list} lists={lists} onClose={onClose} /> : <ListGone list={list} onClose={onClose} />
}

type Items = NonNullable<ComponentProps<'NavItem'>['menu']>

type NavProps = {
  lists: readonly CalendarInfo[]
  signals: ReadonlyMap<string, Signal>
  isStarredOnly: boolean
  onFilter: (isStarredOnly: boolean) => void
  onShow: (id: string, isShown: boolean) => void
  onPaint: (list: CalendarInfo, color: string) => void
  onList: (listing: Listing) => void
}

export function TaskNav({ lists, signals, isStarredOnly, onFilter, onShow, onPaint, onList }: NavProps) {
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

type PageProps = Omit<BoardProps, 'sort'> & Omit<Parameters<typeof AddTask>[0], 'lists' | 'actions'>

export function TaskPageBody(props: PageProps) {
  const { t } = useEnv()
  const [sort, setSort] = useState<TaskSort>('manual')
  return (
    <>
      <AppHeader title={t('cal.tasks')} />
      <Stack gap={4}>
        <AddTask lists={props.lists} home={props.home} typed={props.typed} actions={props.actions} parse={props.parse} onType={props.onType} />
        <Row><SortSelect sort={sort} onSort={setSort} /></Row>
        <TaskLoading />
        <TaskBoard {...props} sort={sort} />
      </Stack>
    </>
  )
}
