import { Button, Dialog, Menu, Row, SelectionBar, Spacer, Stack, Tabs, Text, ToggleChip, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { saidOf, type Teller } from '../shared/act.ts'
import { UndoLine } from '../shared/Frame.tsx'
import { many } from '../shared/format.ts'
import { isFar, mailPath, placePath } from '../shared/paths.ts'
import type { Act, Mail } from '../shared/types.ts'
import { QuickSearch } from './QuickSearch.tsx'
import type { Mailbox } from '../state/useMailbox.ts'
import { useGoing } from '../shared/visit.ts'

type Props = { view: Mail; box: Mailbox; teller: Teller; bar: Parameters<typeof Row>[0]['children']; narrow: boolean; onFilter: () => void; onDates: (query: string) => void }

const STEPS = 60
const COUNTED = 100
const canAct = (place: string) => place !== 'scheduled'

function Everything({ view, box, teller }: Pick<Props, 'view' | 'box' | 'teller'>) {
  const t = useT()
  const [progress, setProgress] = useState(-1)
  const run = async (act: Act) => {
    let after: string | null = null
    let changed = 0
    let refused = false
    let rest = false
    setProgress(0)
    for (let step = 0; step < STEPS; step += 1) {
      const done: { changed: number; next: string | null; rest?: boolean } | null = await teller.ask('post', post('/everything'), { act, place: view.place, q: view.query, unread: view.unread, after })
      refused = done === null
      if (done === null) break
      changed += done.changed
      rest ||= done.rest === true
      setProgress(changed)
      after = rest || done.changed === 0 || ['read', 'unread'].includes(act) || view.query !== '' ? done.next : null
      if (done.next === null) break
    }
    setProgress(-1)
    box.choose([])
    await box.refresh()
    const words = saidOf({ words: many(t, 'everything.done', changed), note: rest ? t('rest') : '' })
    if (!refused) teller.say(words)
    else if (changed > 0) teller.add(words)
  }
  if (progress >= 0) return <Text tone="muted">{many(t, 'everything.done', progress)}</Text>
  const items = view.place === 'drafts' ? [{ id: 'trash', label: t('drafts.discard') }] : (['read', 'archive', 'trash'] as const).map((id) => ({ id, label: t(`act.${id}`) }))
  return <Menu label={t('everything')} items={items} onChoose={(id) => void run(id as Act)} />
}

function EmptyPlace({ view, teller, box }: Pick<Props, 'view' | 'teller' | 'box'>) {
  const t = useT()
  const [asking, setAsking] = useState(false)
  const sure = t(isFar(view.frame.person) ? 'empty.sure.far' : 'empty.sure')
  const why = view.kept > 0 ? `${sure} ${many(t, 'kept', view.kept)}` : sure
  const empty = async () => {
    setAsking(false)
    let done: { complete: boolean } | null = null
    do done = await teller.ask('post', post('/empty'), { place: view.place })
    while (done?.complete === false)
    await box.refresh()
  }
  return (
    <>
      <Button variant="outlined" onPress={() => setAsking(true)}>{t(`empty.now.${view.place}`)}</Button>
      <Dialog title={t(`empty.now.${view.place}`)} description={why} open={asking} onClose={() => setAsking(false)}>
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

function Tools({ view, box, teller, narrow, onFilter, onDates }: Pick<Props, 'view' | 'box' | 'teller' | 'narrow' | 'onFilter' | 'onDates'>) {
  const t = useT()
  const visit = useGoing()
  const { rows } = box
  const { place, query, unread } = view
  const isChoosable = canAct(place) && !narrow
  if (query !== '') {
    return (
      <>
        <QuickSearch query={query} rows={rows} onDates={onDates} />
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
      {(isChoosable && !['drafts', 'sent'].includes(place) && rows.length > 0) || unread ? <ToggleChip label={t('unread')} pressed={unread} onChange={(on) => void visit('get', mailPath({ place, query: '', unread: on }))} /> : null}
    </>
  )
}

export function ListBar({ view, box, teller, bar, narrow, onFilter, onDates }: Props) {
  const t = useT()
  const { place } = view
  const { rows, chosen } = box
  const kinds = view.query === '' && view.tabs.length > 0 ? <Kinds view={view} /> : null
  const isBin = place === 'spam' || place === 'trash'
  const tools = <Row gap={1} wrap={kinds === null}>{kinds}<Tools view={view} box={box} teller={teller} narrow={narrow} onFilter={onFilter} onDates={onDates} /></Row>
  return (
    <Stack gap={2}>
      <SelectionBar count={canAct(place) ? chosen.length : 0} total={rows.length} onAll={() => box.choose(rows.map((row) => row.id))} onClear={() => box.choose([])} resting={tools}>
        {bar}
        {chosen.length === rows.length && box.more && !view.list.unsure ? <Everything view={view} box={box} teller={teller} /> : null}
      </SelectionBar>
      {narrow && view.query === '' ? <UndoLine teller={teller} /> : null}
      {isBin && rows.length > 0 ? <Text tone="muted" size="small">{t(isFar(view.frame.person) ? 'bin.note.far' : 'bin.note')}</Text> : null}
    </Stack>
  )
}
