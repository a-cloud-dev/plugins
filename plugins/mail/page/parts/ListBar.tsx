import { Button, Dialog, IconButton, Menu, Row, Spacer, Stack, Tabs, Text, ToggleChip, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { UndoLine } from '../shared/Frame.tsx'
import { many } from '../shared/format.ts'
import { mailPath, placePath } from '../shared/paths.ts'
import type { Act, Mail } from '../shared/types.ts'
import { QuickSearch } from './QuickSearch.tsx'
import type { Mailbox } from '../state/useMailbox.ts'
import { useGoing } from '../shared/visit.ts'

type Props = { view: Mail; box: Mailbox; teller: Teller; bar: Parameters<typeof Row>[0]['children']; narrow: boolean; forced: boolean; onFilter: () => void }

const STEPS = 60
const COUNTED = 100
const canAct = (place: string) => !['drafts', 'scheduled'].includes(place)

function Everything({ view, box, teller }: Pick<Props, 'view' | 'box' | 'teller'>) {
  const t = useT()
  const [progress, setProgress] = useState(-1)
  const run = async (act: Act) => {
    let after: string | null = null
    let changed = 0
    let refused = false
    setProgress(0)
    for (let step = 0; step < STEPS; step += 1) {
      const done: { changed: number; next: string | null } | null = await teller.ask('post', post('/everything'), { act, place: view.place, q: view.query, unread: view.unread, after })
      refused = done === null
      if (done === null) break
      changed += done.changed
      setProgress(changed)
      after = done.changed === 0 || ['read', 'unread'].includes(act) || view.query !== '' ? done.next : null
      if (done.next === null) break
    }
    setProgress(-1)
    box.choose([])
    await box.refresh()
    if (!refused) teller.say(many(t, 'everything.done', changed))
  }
  if (progress >= 0) return <Text tone="muted">{many(t, 'everything.done', progress)}</Text>
  const items = (['read', 'archive', 'trash'] as const).map((id) => ({ id, label: t(`act.${id}`) }))
  return <Menu label={t('everything')} items={items} onChoose={(id) => void run(id as Act)} />
}

function EmptyPlace({ view, teller, box }: Pick<Props, 'view' | 'teller' | 'box'>) {
  const t = useT()
  const [asking, setAsking] = useState(false)
  const empty = async () => {
    setAsking(false)
    for (let step = 0; step < STEPS; step += 1) {
      const done: { complete: boolean } | null = await teller.ask('post', post('/empty'), { place: view.place })
      if (done === null || done.complete) break
    }
    await box.refresh()
  }
  return (
    <>
      <Button variant="outlined" onPress={() => setAsking(true)}>{t(`empty.now.${view.place}`)}</Button>
      <Dialog title={t(`empty.now.${view.place}`)} description={t('empty.sure')} open={asking} onClose={() => setAsking(false)}>
        <Row gap={2} align="end">
          <Button variant="text" onPress={() => setAsking(false)}>{t('cancel')}</Button>
          <Button variant="danger" onPress={() => void empty()}>{t('message.delete')}</Button>
        </Row>
      </Dialog>
    </>
  )
}

function Kinds({ view }: Pick<Props, 'view'>) {
  const t = useT()
  const items = [
    { id: 'inbox', label: t('category.primary'), to: placePath('inbox') },
    ...view.tabs.map(({ name, unread }) => {
      const words = t(`category.${name}`)
      const amount = unread >= COUNTED ? `${COUNTED - 1}+` : String(unread)
      return { id: `category:${name}`, label: unread > 0 ? `${words} (${amount})` : words, to: placePath(`category:${name}`) }
    }),
  ]
  return <Tabs label={t('categories')} active={view.place} items={items} />
}

function Chosen({ view, box, teller, bar }: Pick<Props, 'view' | 'box' | 'teller' | 'bar'>) {
  const t = useT()
  const { rows, chosen } = box
  const all = chosen.length === rows.length
  return (
    <Row gap={1} wrap>
      {chosen.length > 0 ? <IconButton icon="close" label={t('choose.none')} onPress={() => box.choose([])} /> : null}
      {chosen.length > 0 ? <Text>{many(t, 'chosen', chosen.length)}</Text> : null}
      {bar}
      {all ? null : <Button variant="text" onPress={() => box.choose(rows.map((row) => row.id))}>{t('choose.all')}</Button>}
      {all && box.more ? <Everything view={view} box={box} teller={teller} /> : null}
      <Spacer />
      <UndoLine teller={teller} />
    </Row>
  )
}

function Tools({ view, box, teller, narrow, onFilter }: Pick<Props, 'view' | 'box' | 'teller' | 'narrow' | 'onFilter'>) {
  const t = useT()
  const visit = useGoing()
  const { rows } = box
  const { place, query, unread } = view
  const isChoosable = canAct(place) && !narrow
  if (query !== '') {
    return (
      <>
        <QuickSearch query={query} rows={rows} />
        <Button variant="text" onPress={onFilter}>{t('filter.new')}</Button>
        <Spacer />
        <UndoLine teller={teller} />
        {isChoosable && rows.length > 0 ? <Button variant="text" onPress={() => box.choose(rows.map((row) => row.id))}>{t('choose.all')}</Button> : null}
      </>
    )
  }
  return (
    <>
      {(place === 'spam' || place === 'trash') && rows.length > 0 ? <EmptyPlace view={view} teller={teller} box={box} /> : null}
      <Spacer />
      {narrow ? null : <UndoLine teller={teller} />}
      {isChoosable && rows.length > 0 ? <Button variant="text" onPress={() => box.choose(rows.map((row) => row.id))}>{t('choose.all')}</Button> : null}
      {(isChoosable && rows.length > 0) || unread ? <ToggleChip label={t('unread')} pressed={unread} onChange={(on) => void visit('get', mailPath({ place, query: '', unread: on }))} /> : null}
    </>
  )
}

export function ListBar({ view, box, teller, bar, narrow, forced, onFilter }: Props) {
  const t = useT()
  const { place } = view
  const isActing = canAct(place) && (forced || box.chosen.length > 0)
  const kinds = view.query === '' && view.tabs.length > 0 ? <Kinds view={view} /> : null
  const isBin = place === 'spam' || place === 'trash'
  return (
    <Stack gap={2}>
      {isActing ? <Chosen view={view} box={box} teller={teller} bar={bar} /> : <Row gap={1} wrap={kinds === null}>{kinds}<Tools view={view} box={box} teller={teller} narrow={narrow} onFilter={onFilter} /></Row>}
      {narrow && !isActing && view.query === '' ? <UndoLine teller={teller} /> : null}
      {isBin && box.rows.length > 0 ? <Text tone="muted" size="small">{t('bin.note')}</Text> : null}
    </Stack>
  )
}
