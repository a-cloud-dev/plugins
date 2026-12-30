import { Dialog, Form, Stack, Text, TextField, useState } from '@a-cloud/ui'
import { calendarsApi } from '@/data/calendars'
import { listsApi } from '@/data/tasks'
import type { CalendarInfo } from '@/engine/model'
import { useEnv } from '@/state/env'
import { Buttons, ColourSelect, useRequest } from './CalendarForms.tsx'
import { freeColour } from './colours.ts'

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
