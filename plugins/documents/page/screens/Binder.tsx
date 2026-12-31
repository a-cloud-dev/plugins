import { AppHeader, Button, Dialog, FilePicker, IconButton, Menu, Page, Stack, Surface, Text, Toast, useAct, useEffect, useFormat, useMemo, useState, useSurface, useT, useVisit } from '@a-cloud/ui'
import { type Binder as Props, get, post } from '../generated.ts'
import { Adding } from './Adding.tsx'
import { useGiving, usePlaceBefore } from './useGiving.ts'

const WORDS = ['whole', 'loading', 'unloaded', 'looking', 'none.empty', 'none.marks', 'found.empty', 'found.marks', 'nothing', 'hint', 'page', 'page.of', 'turned', 'file', 'file.first', 'file.new', 'join', 'pages', 'one', 'left', 'right', 'back', 'on', 'cut', 'remove'] as const
const WAYS = ['each', 'empty', 'marks'] as const
const MOST_FILES = 50
const MOST_PAGES = 500
const MOST_TOGETHER = 5000
const MOST_PAPERS = 20

type Leaf = { source: number; page: number; turns: number }
type Plan = { results: Leaf[][]; isChanged: boolean; dropped: number; canUndo: boolean }

const START: Plan = { results: [], isChanged: false, dropped: 0, canUndo: false }

const isPlan = (data: unknown): data is Plan => typeof data === 'object' && data !== null && 'results' in data && Array.isArray(data.results)
const isRefused = (data: unknown): data is { id: number } => typeof data === 'object' && data !== null && 'id' in data && typeof data.id === 'number'

function Asking({ binder, plan, open, onClose, onSave }: { binder: Props; plan: Plan; open: boolean; onClose: () => void; onSave: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const { papers, writable, folder } = binder
  const name = papers[0]?.name ?? ''
  const count = plan.results[0]?.length ?? 0
  const made = plan.results.length - (writable ? 1 : 0)
  const lines = [
    writable ? fill('bind.save.replaced', { name, pages: count === 1 ? t('bind.one') : fill('bind.pages', { count: String(count) }) }) : fill('bind.save.kept', { name }),
    made > 0 ? fill(folder ? 'bind.save.new' : 'bind.save.asks', { count: String(made), folder: folder ?? '' }) : '',
    plan.dropped > 0 ? fill('bind.save.dropped', { count: String(plan.dropped) }) : '',
    papers.length > 1 ? t('bind.save.others') : '',
  ]
  return (
    <Dialog title={t('bind.save')} open={open} onClose={onClose} confirm={{ label: t('save') }} onConfirm={onSave}>
      <Stack gap={2}>{lines.filter(Boolean).map((line) => <Text key={line}>{line}</Text>)}</Stack>
    </Dialog>
  )
}

function Tools({ plan, isBusy, send, onAdd, onSave, onLeave }: { plan: Plan; isBusy: boolean; send: (type: string) => void; onAdd: (() => void) | undefined; onSave: () => void; onLeave: () => void }) {
  const t = useT()
  return (
    <>
      <IconButton icon="undo" label={t('undo')} disabled={!plan.canUndo} onPress={() => send('undo')} />
      <IconButton icon="zoom-in" label={t('bind.larger')} onPress={() => send('larger')} />
      <IconButton icon="plus" label={t('bind.add')} disabled={!onAdd} onPress={onAdd} />
      <Menu label={t('bind.split')} items={WAYS.map((id) => ({ id, label: t(`bind.${id}`) }))} onChoose={send} />
      <Button variant="text" onPress={onLeave}>{t('cancel')}</Button>
      <Button variant="filled" disabled={!plan.isChanged || plan.results.length === 0 || isBusy} onPress={onSave}>{t('save')}</Button>
    </>
  )
}

function useRevisit(binder: Props) {
  const visit = useVisit()
  const { papers } = binder
  const go = (ids: number[]) => visit('get', get('/pages'), { ids: ids.join(',') }, { background: true })
  return {
    add: (id: number) => go([...papers.map((paper) => paper.id), id]),
    without: (id: number) => go(papers.map((paper) => paper.id).filter((one) => one !== id)),
  }
}

export function Binder(binder: Props) {
  const t = useT()
  const { fill } = useFormat()
  const act = useAct()
  const surface = useSurface()
  const revisit = useRevisit(binder)
  const { goBack } = usePlaceBefore()
  const [plan, setPlan] = useState(START)
  const [asking, setAsking] = useState<'add' | 'save' | 'leave' | null>(null)
  const giving = useGiving(act, post('/pages'), () => void goBack())
  const words = useMemo(() => Object.fromEntries(WORDS.map((word) => [word, t(`bind.${word}`)])), [t])
  const { papers, writable } = binder
  const keyOf = (id: number) => `paper-${id}`
  useEffect(() => surface.focus(), [])

  const hear = ({ type, data }: { type: string; data: unknown }) => {
    if (type === 'plan' && isPlan(data)) setPlan(data)
    if (type !== 'refused' || !isRefused(data)) return
    const paper = papers.find(({ id }) => id === data.id)
    act.say(fill('bind.refused', { name: paper?.name ?? '' }))
    if (papers.length > 1) void revisit.without(data.id)
  }
  const save = () => {
    setAsking(null)
    const used = papers.filter(({ id }, at) => at === 0 || plan.results.flat().some(({ source }) => source === id))
    const places = new Map(used.map(({ id }, at) => [id, at]))
    const results = plan.results.map((file) => file.map((leaf) => ({ ...leaf, source: places.get(leaf.source) ?? 0 })))
    void giving.give({ sources: used.map(({ id, version }) => ({ id, version })), results, anyway: false })
  }
  const tooMuch = () => {
    if (plan.results.length > MOST_FILES) return t('bind.many')
    return plan.results.some((file) => file.length > MOST_PAGES) || plan.results.flat().length > MOST_TOGETHER ? t('bind.long') : ''
  }
  const ask = () => (tooMuch() ? act.say(tooMuch()) : setAsking('save'))
  const leave = () => (plan.canUndo ? setAsking('leave') : void goBack())
  const files = Object.fromEntries(papers.map(({ id }) => [keyOf(id), keyOf(id)]))
  return (
    <Page title={t('bind')} fill unsaved={plan.isChanged && !act.busy}>
      <AppHeader title={papers.length === 1 ? (papers[0]?.name ?? '') : t('bind')} back={t('all')} onBack={leave}>
        <Tools plan={plan} isBusy={act.busy} send={surface.send} onAdd={papers.length < MOST_PAPERS ? () => setAsking('add') : undefined} onSave={ask} onLeave={leave} />
      </AppHeader>
      <Surface name="bind" label={t('bind.whole')} surface={surface} height="fill" files={files} data={{ papers: papers.map(({ id, name }) => ({ id, name, file: keyOf(id) })), isReplaced: writable, words }} onMessage={hear} />
      <Asking binder={binder} plan={plan} open={asking === 'save'} onClose={() => setAsking(null)} onSave={save} />
      <Dialog title={t('bind.leave')} open={asking === 'leave'} onClose={() => setAsking(null)} confirm={{ label: t('bind.leave.yes'), danger: true }} onConfirm={() => void goBack()}>
        <Text>{t('bind.leave.text')}</Text>
      </Dialog>
      <Dialog title={t('bind.signed')} open={giving.asks === 'signed'} onClose={giving.leave} confirm={{ label: t('bind.signed.yes'), danger: true }} onConfirm={() => void giving.anyway()}>
        <Text>{t('bind.signed.text')}</Text>
      </Dialog>
      <FilePicker label={t('bind.where')} kind="folder" write="needed" open={giving.asks === 'folder'} onClose={giving.leave} onChoose={({ id }) => void giving.into(String(id))} />
      {asking === 'add' ? <Adding act={act} first={papers[0]?.id ?? 0} held={papers.map(({ id }) => id)} onClose={() => setAsking(null)} onAdd={(id) => (setAsking(null), void revisit.add(id))} /> : null}
      {act.message ? <Toast key={act.message} message={act.message} /> : null}
    </Page>
  )
}
