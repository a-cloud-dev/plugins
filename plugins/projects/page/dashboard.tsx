import { AppHeader, Button, Dialog, Empty, Form, Menu, Row, Select, Stack, Text, TextField, useState } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { GadgetDialog, type GadgetDraft } from './gadget-dialog.tsx'
import { Gadget, type GadgetAction } from './gadget.tsx'
import { get, post } from './generated.ts'
import { useText } from './model.ts'
import { ShareWith } from './share-with.tsx'
import { Shell } from './shell.tsx'
import type { DashboardView, Frame, GadgetData, Gadget as GadgetView, Names } from './types.ts'

type Opened = 'gadget' | 'new' | 'rename' | 'share'
type DashboardProps = { frame: Frame; names: Names; gadgets: GadgetData[]; dashboards: DashboardView[]; chosen: number | null }

const addressOf = (id: number | null) => get((id === null ? '/dashboard' : `/dashboard?id=${id}`) as '/dashboard')

function NameDashboard({ dashboard, error, onSave, onClose }: { dashboard?: DashboardView | undefined; error: string; onSave: (name: string) => Promise<boolean>; onClose: () => void }) {
  const t = useText()
  const [name, setName] = useState(dashboard?.name ?? '')
  const submit = async () => {
    if (await onSave(name)) onClose()
  }
  return (
    <Dialog title={t(dashboard ? 'prj.dashboard.rename' : 'prj.dashboard.new')} open onClose={onClose}>
      <Form error={error} onSubmit={() => void submit()}>
        <TextField label={t('prj.dashboard.name')} required autoFocus maxLength={80} value={name} onChange={setName} />
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
          <Button type="submit" variant="filled" disabled={name.trim() === ''}>{t(dashboard ? 'prj.save' : 'prj.create')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}

export function Dashboard({ frame, names, gadgets, dashboards, chosen }: DashboardProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [opened, setOpened] = useState<Opened | null>(null)
  const [edited, setEdited] = useState<GadgetView | null>(null)
  const dashboard = dashboards.find((entry) => entry.id === chosen)
  const canEdit = dashboard?.mine ?? true
  const back = addressOf(chosen)
  const titled = (entry?: DashboardView) => entry?.name || t('prj.nav.dashboard')
  const change = (wanted: object, next = back) => act('post', post('/dashboard'), { change: wanted, back: next })
  const save = (gadget: GadgetDraft) => change(edited ? { action: 'editGadget', id: edited.id, gadget } : { action: 'addGadget', dashboard: chosen, gadget })
  const open = (what: Opened, gadget: GadgetView | null = null) => {
    setEdited(gadget)
    setOpened(what)
  }
  const close = () => setOpened(null)
  const onGadget = (gadget: GadgetView, action: GadgetAction) => {
    if (action === 'edit') return open('gadget', gadget)
    if (action === 'remove') return void change({ action: 'removeGadget', id: gadget.id })
    void change({ action: 'moveGadget', id: gadget.id, by: action === 'up' ? -1 : 1 })
  }
  const choose = (id: string) => {
    if (id !== 'remove') return open(id as Opened)
    void change({ action: 'remove', id: chosen }, addressOf(null))
  }
  const items = [
    { id: 'new', label: t('prj.dashboard.new'), icon: 'plus' } as const,
    ...(dashboard?.mine
      ? [
          { id: 'rename', label: t('prj.filter.renameAction'), icon: 'edit' } as const,
          { id: 'share', label: t('prj.filter.shareAction'), icon: 'people' } as const,
          { id: 'remove', label: t('prj.dashboard.delete'), icon: 'trash', danger: true, separator: true } as const,
        ]
      : []),
  ]
  const own = chosen === null ? [{ value: '', label: t('prj.dashboard.own') }] : []
  const choices = [...own, ...dashboards.map((entry) => ({ value: String(entry.id), label: entry.mine ? entry.name || t('prj.dashboard.own') : `${titled(entry)} · ${entry.ownerName}` }))]
  const button = canEdit ? <Button variant="filled" onPress={() => open('gadget')}>{t('prj.dashboard.add')}</Button> : null
  return (
    <Shell frame={frame} title={titled(dashboard)} active="dashboard" back={back} creating={creating} onCreating={setCreating}>
      <AppHeader title={choices.length > 1 ? t('prj.nav.dashboard') : titled(dashboard)}>
        {choices.length > 1 ? <Select compact label={t('prj.nav.dashboard')} value={String(chosen ?? '')} options={choices} onChange={(id) => void visit('get', addressOf(id === '' ? null : Number(id)))} /> : null}
        {gadgets.length > 0 ? button : null}
        <Menu label={t('prj.more')} icon="more" items={items} onChoose={choose} />
      </AppHeader>
      {dashboard && !dashboard.mine ? <Text tone="muted">{t('prj.dashboard.foreign', { name: dashboard.ownerName })}</Text> : null}
      {gadgets.length === 0 ? <Empty icon="chart" title={t('prj.dashboard.empty')} body={t('prj.dashboard.emptyBody')}>{button}</Empty> : null}
      <Stack gap={4} columns={2}>
        {gadgets.map((data, index) => <Gadget key={data.gadget.id} data={data} names={names} place={{ first: index === 0, last: index === gadgets.length - 1 }} onAct={canEdit ? (action) => onGadget(data.gadget, action) : undefined} />)}
      </Stack>
      {opened === 'gadget' ? <GadgetDialog gadget={edited} filters={frame.filters} error={error} onSave={save} onClose={close} /> : null}
      {opened === 'new' ? <NameDashboard error={error} onSave={(name) => change({ action: 'add', name })} onClose={close} /> : null}
      {opened === 'rename' ? <NameDashboard dashboard={dashboard} error={error} onSave={(name) => change({ action: 'rename', id: chosen, name })} onClose={close} /> : null}
      {opened === 'share' && chosen !== null ? <ShareWith kind="dashboard" id={chosen} title={t('prj.dashboard.shareTitle', { name: titled(dashboard) })} hint={t('prj.dashboard.shareHint')} onClose={close} /> : null}
    </Shell>
  )
}
