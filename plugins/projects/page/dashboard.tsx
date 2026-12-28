import { AppHeader, Button, Empty, Menu, Row, Select, Stack, Text, useState } from '@a-cloud/ui'
import { AskName } from './ask.tsx'
import { useAct, useTurn } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { GadgetDialog, type GadgetAction, type GadgetDraft } from './gadget-dialog.tsx'
import { Gadget } from './gadget.tsx'
import { get, post } from './generated.ts'
import { useText } from './model.ts'
import { readyGadgets } from './ready-gadgets.ts'
import { HeadActions } from './head-actions.tsx'
import { ShareWith } from './share-with.tsx'
import { Shell } from './shell.tsx'
import { Wallboard } from './wallboard.tsx'
import type { DashboardView, Frame, GadgetData, Gadget as GadgetView, Names } from './types.ts'

type Opened = 'gadget' | 'new' | 'rename' | 'share'
type DashboardProps = { frame: Frame; names: Names; gadgets: GadgetData[]; dashboards: DashboardView[]; chosen: number | null; wall: boolean }

const addressOf = (id: number | null) => get((id === null ? '/dashboard' : `/dashboard?id=${id}`) as '/dashboard')

const wallOf = (id: number | null) => get(`/dashboard?${id === null ? '' : `id=${id}&`}wall=true` as '/dashboard')

export function Dashboard({ frame, names, gadgets, dashboards, chosen, wall }: DashboardProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [opened, setOpened] = useState<Opened | null>(null)
  const [edited, setEdited] = useState<GadgetView | null>(null)
  const [changing, setChanging] = useState(false)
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
  const named = async (wanted: object) => {
    if (await change(wanted)) close()
  }
  const onGadget = (gadget: GadgetView, action: GadgetAction) => {
    if (action === 'remove') return void change({ action: 'removeGadget', id: gadget.id })
    void change({ action: 'moveGadget', id: gadget.id, by: action === 'up' ? -1 : 1 })
  }
  const choose = (id: string) => {
    if (id === 'wall') return void visit('get', wallOf(chosen))
    if (id !== 'remove') return open(id as Opened)
    void change({ action: 'remove', id: chosen }, addressOf(null))
  }
  if (wall) return <Wallboard title={titled(dashboard)} gadgets={gadgets} names={names} here={wallOf(chosen)} back={back} />
  const items = [
    ...(gadgets.length > 0 ? [{ id: 'wall', label: t('prj.wall'), icon: 'board' } as const] : []),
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
  const ready = canEdit ? (
    <Row gap={2} wrap>
      <Button variant="filled" onPress={() => void change({ action: 'addGadgets', dashboard: chosen, gadgets: readyGadgets(t) })}>{t('prj.dashboard.ready')}</Button>
      <Button variant="outlined" onPress={() => open('gadget')}>{t('prj.dashboard.add')}</Button>
    </Row>
  ) : null
  return (
    <Shell frame={frame} title={titled(dashboard)} active="dashboard" back={back} creating={creating} onCreating={setCreating}>
      <AppHeader title={choices.length > 1 ? t('prj.nav.dashboard') : titled(dashboard)}>
        {choices.length > 1 ? <Select compact label={t('prj.nav.dashboard')} value={String(chosen ?? '')} options={choices} onChange={(id) => void visit('get', addressOf(id === '' ? null : Number(id)))} /> : null}
        <HeadActions>
          {canEdit && gadgets.length > 0 && !changing ? <Button variant="outlined" onPress={() => setChanging(true)}>{t('prj.edit')}</Button> : null}
          {changing && gadgets.length > 0 ? <Button variant="outlined" onPress={() => open('gadget')}>{t('prj.dashboard.add')}</Button> : null}
          {changing && gadgets.length > 0 ? <Button variant="filled" onPress={() => setChanging(false)}>{t('prj.dashboard.done')}</Button> : null}
          <Menu label={t('prj.more')} icon="more" items={items} onChoose={choose} />
        </HeadActions>
      </AppHeader>
      {dashboard && !dashboard.mine ? <Text tone="muted">{t('prj.dashboard.foreign', { name: dashboard.ownerName })}</Text> : null}
      {gadgets.length === 0 ? <Empty icon="chart" title={t('prj.dashboard.empty')} body={t('prj.dashboard.emptyBody')}>{ready}</Empty> : null}
      <Stack gap={4} columns={2}>
        {gadgets.map((data) => <Gadget key={data.gadget.id} data={data} names={names} onEdit={canEdit && changing ? () => open('gadget', data.gadget) : undefined} />)}
      </Stack>
      {opened === 'gadget' ? <GadgetDialog gadget={edited} place={{ first: gadgets[0]?.gadget.id === edited?.id, last: gadgets.at(-1)?.gadget.id === edited?.id }} onAct={(action) => { if (edited) onGadget(edited, action) }} filters={frame.filters} error={error} onSave={save} onClose={close} /> : null}
      {opened === 'new' ? <AskName title={t('prj.dashboard.new')} label={t('prj.dashboard.name')} save={t('prj.create')} error={error} onSave={(name) => void named({ action: 'add', name })} onClose={close} /> : null}
      {opened === 'rename' ? <AskName title={t('prj.dashboard.rename')} label={t('prj.dashboard.name')} start={dashboard?.name} error={error} onSave={(name) => void named({ action: 'rename', id: chosen, name })} onClose={close} /> : null}
      {opened === 'share' && chosen !== null ? <ShareWith kind="dashboard" id={chosen} title={t('prj.dashboard.shareTitle', { name: titled(dashboard) })} hint={t('prj.dashboard.shareHint')} onClose={close} /> : null}
    </Shell>
  )
}
