import { AppHeader, Button, Dialog, Empty, Form, IconButton, List, ListItem, Row, Section, Select, Stack, Text, TextField, useState } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { listAddress } from './address.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get, post, remove } from './generated.ts'
import { priorityOf, useText } from './model.ts'
import { Shell } from './shell.tsx'
import type { Frame, GadgetData, Names } from './types.ts'
import { IssueTable } from './issue-table.tsx'

const HOME = get('/dashboard')
const KINDS = ['list', 'count']
const GROUPS = ['status', 'priority', 'assignee', 'type']
const FIRST_QUERY = 'assignee = currentUser() AND statusCategory != Done'

function Buckets({ data }: { data: GadgetData }) {
  const t = useText()
  const peak = Math.max(1, ...data.buckets.map((bucket) => bucket.count))
  const label = (text: string) => (data.gadget.groupBy === 'priority' ? t(priorityOf(Number(text)).key) : text || t('prj.unassigned'))
  return (
    <List label={data.gadget.title} empty={t('prj.dashboard.none')}>
      {data.buckets.map((bucket) => (
        <ListItem key={bucket.label} title={label(bucket.label)} meta={String(bucket.count)} trailing={[{ kind: 'progress', value: bucket.count / peak, label: String(bucket.count) }]} />
      ))}
    </List>
  )
}

function Gadget({ data, names, onRemove }: { data: GadgetData; names: Names; onRemove: () => void }) {
  const t = useText()
  const visit = useTurn()
  const { gadget, total, error } = data
  return (
    <Section title={`${gadget.title} (${total})`} hint={gadget.query || undefined}>
      <Row gap={1} align="end">
        <IconButton icon="open" label={`${t('prj.release.issues')}: ${gadget.title}`} onPress={() => void visit('get', listAddress('/search', { q: gadget.query }))} />
        <IconButton icon="close" label={`${t('prj.dashboard.remove')}: ${gadget.title}`} onPress={onRemove} />
      </Row>
      {error === null ? null : <Text tone="danger">{error}</Text>}
      {gadget.kind === 'list' ? <IssueTable label={gadget.title} issues={data.issues} names={names} empty={t('prj.dashboard.none')} columns={['priority', 'key', 'status']} /> : <Buckets data={data} />}
    </Section>
  )
}

function GadgetDialog({ filters, error, onAdd, onClose }: { filters: Frame['filters']; error: string; onAdd: (gadget: object) => Promise<boolean>; onClose: () => void }) {
  const t = useText()
  const [draft, setDraft] = useState({ title: '', kind: 'list', query: FIRST_QUERY, groupBy: 'status' })
  const set = (changes: Partial<typeof draft>) => setDraft({ ...draft, ...changes })
  const submit = async () => {
    const { groupBy, ...gadget } = draft
    if (await onAdd(gadget.kind === 'count' ? { ...gadget, groupBy } : gadget)) onClose()
  }
  const pick = (id: string) => {
    const filter = filters.find((entry) => String(entry.id) === id)
    if (filter) set({ query: filter.query, title: draft.title || filter.name })
  }
  return (
    <Dialog title={t('prj.dashboard.add')} open onClose={onClose}>
      <Form error={error} onSubmit={() => void submit()}>
        <TextField label={t('prj.dashboard.title')} required autoFocus maxLength={100} value={draft.title} onChange={(title) => set({ title })} />
        <Select label={t('prj.dashboard.kind')} value={draft.kind} options={KINDS.map((id) => ({ value: id, label: t(`prj.dashboard.${id}`) }))} onChange={(kind) => set({ kind })} />
        {draft.kind === 'count' ? <Select label={t('prj.dashboard.groupBy')} value={draft.groupBy} options={GROUPS.map((id) => ({ value: id, label: t(`prj.group.${id}`) }))} onChange={(groupBy) => set({ groupBy })} /> : null}
        {filters.length > 0 ? <Select label={t('prj.dashboard.filter')} value={String(filters.find((filter) => filter.query === draft.query)?.id ?? '')} options={[{ value: '', label: '—' }, ...filters.map((filter) => ({ value: String(filter.id), label: filter.name }))]} onChange={pick} /> : null}
        <TextField label={t('prj.dashboard.query')} maxLength={2000} value={draft.query} onChange={(query) => set({ query })} />
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
          <Button type="submit" variant="filled" disabled={draft.title.trim() === ''}>{t('prj.create')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}

export function Dashboard({ frame, names, gadgets }: { frame: Frame; names: Names; gadgets: GadgetData[] }) {
  const t = useText()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [adding, setAdding] = useState(false)
  const add = (gadget: object) => act('post', post('/dashboard/gadgets'), { gadget, back: HOME })
  const drop = (id: number) => void act('delete', remove(`/dashboard/gadgets/${id}`), { back: HOME })
  const button = <Button variant="filled" onPress={() => setAdding(true)}>{t('prj.dashboard.add')}</Button>
  return (
    <Shell frame={frame} title={t('prj.nav.dashboard')} active="dashboard" back={HOME} creating={creating} onCreating={setCreating}>
      <AppHeader title={t('prj.nav.dashboard')}>{gadgets.length > 0 ? button : null}</AppHeader>
      {gadgets.length === 0 ? <Empty icon="chart" title={t('prj.dashboard.empty')} body={t('prj.dashboard.emptyBody')}>{button}</Empty> : null}
      <Stack gap={4} columns={2}>
        {gadgets.map((data) => <Gadget key={data.gadget.id} data={data} names={names} onRemove={() => drop(data.gadget.id)} />)}
      </Stack>
      {adding ? <GadgetDialog filters={frame.filters} error={error} onAdd={add} onClose={() => setAdding(false)} /> : null}
    </Shell>
  )
}
