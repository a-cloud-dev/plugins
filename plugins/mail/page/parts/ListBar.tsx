import { Button, Checkbox, Dialog, IconButton, Menu, Row, Spacer, Text, ToggleChip, useState, useT, useVisit } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { fill, many } from '../shared/format.ts'
import { mailPath } from '../shared/paths.ts'
import type { Act, Mail } from '../shared/types.ts'
import type { Mailbox } from '../state/useMailbox.ts'

type Props = { view: Mail; box: Mailbox; teller: Teller; bar: Parameters<typeof Row>[0]['children']; here: string; forced: boolean; onFilter: () => void }

const STEPS = 60

function Everything({ view, box, teller }: Pick<Props, 'view' | 'box' | 'teller'>) {
  const t = useT()
  const [progress, setProgress] = useState(-1)
  const run = async (act: Act) => {
    let after: string | null = null
    let changed = 0
    setProgress(0)
    for (let step = 0; step < STEPS; step += 1) {
      const done: { changed: number; next: string | null } | null = await teller.ask('post', post('/everything'), { act, place: view.place, q: view.query, unread: view.unread, after })
      if (done === null) break
      changed += done.changed
      setProgress(changed)
      after = ['read', 'unread'].includes(act) || view.query !== '' ? done.next : null
      if (done.next === null) break
    }
    setProgress(-1)
    box.choose([])
    await box.refresh()
    teller.say(many(t, 'everything.done', changed))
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

export function ListBar({ view, box, teller, bar, here, forced, onFilter }: Props) {
  const t = useT()
  const visit = useVisit()
  const { rows, chosen } = box
  const { place } = view
  const acts = !['drafts', 'scheduled'].includes(place)
  const all = rows.length > 0 && chosen.length === rows.length
  if (rows.length === 0 && !view.unread && view.query === '') return null
  return (
    <Row gap={1} wrap>
      {acts ? <Checkbox label={chosen.length > 0 ? many(t, 'chosen', chosen.length) : t('choose.all')} checked={all} onChange={(on) => box.choose(on ? rows.map((row) => row.id) : [])} /> : null}
      {acts && (forced || chosen.length > 0) ? bar : null}
      {all && box.more ? <Everything view={view} box={box} teller={teller} /> : null}
      {chosen.length > 0 ? null : (
        <>
          {acts && view.query === '' ? <ToggleChip label={t('unread')} pressed={view.unread} onChange={(on) => void visit('get', mailPath({ place, query: '', unread: on }))} /> : null}
          {view.query === '' ? null : <Text tone="muted">{fill(t('search.for'), { query: view.query })}</Text>}
          {view.query === '' ? null : <Button variant="text" onPress={onFilter}>{t('filter.new')}</Button>}
          <Spacer />
          {(place === 'spam' || place === 'trash') && rows.length > 0 ? <EmptyPlace view={view} teller={teller} box={box} /> : null}
          <IconButton icon="download" label={t('refresh')} onPress={() => void visit('get', here)} />
        </>
      )}
    </Row>
  )
}
