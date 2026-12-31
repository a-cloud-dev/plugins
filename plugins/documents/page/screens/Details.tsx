import { Button, Callout, FileActions, FileLink, List, ListItem, Menu, Row as Line, SidePanel, Stack, Text, useFormat, useState, useT } from '@a-cloud/ui'
import { get, post, type Row, type Shelf } from '../generated.ts'
import { Alike } from './Alike.tsx'
import { DueOf, DueSetting } from './Due.tsx'
import { Exporting } from './Exporting.tsx'
import { Fields } from './Fields.tsx'
import { FilingOf } from './Filing.tsx'
import { NoteSetting, NotesOf } from './Notes.tsx'
import { OwnValues } from './OwnValues.tsx'
import { BLANK, type Draft } from './draft.ts'
import { Rule } from './Rule.tsx'
import { canUnlock, frontOf, hasPages, useFields, useSaid } from './said.ts'
import { Unlock } from './Unlock.tsx'
import type { Queue } from './useQueue.ts'
import type { Browsing } from './useShelf.ts'
import { NOTHING } from './wanted.ts'

const AGAIN = ['stopped', 'pages', 'damaged']

type Read = { pages: { number: number; text: string; unread: boolean }[]; more: number | null }
function Reading({ row, browsing }: { row: Row; browsing: Browsing }) {
  const t = useT()
  const { fill } = useFormat()
  const [read, setRead] = useState<Read | null>(null)
  const more = async (from: number) => {
    const next = await browsing.act.ask<Read>('get', get(`/documents/${row.id}/text`), { from: String(from) })
    if (next) setRead({ more: next.more, pages: [...(read?.pages ?? []), ...next.pages] })
  }
  if (!read) return <Button onPress={() => void more(0)}>{t('text.show')}</Button>
  return (
    <Stack gap={3}>
      {read.pages.map((page) => (
        <Stack key={page.number} gap={1}>
          <Text tone="muted">{fill('page', { number: String(page.number) })}</Text>
          {page.text ? page.text.split('\n').map((line, at) => <Text key={at}>{line}</Text>) : <Text tone="subtle">{t(page.unread ? 'text.unread' : 'text.empty')}</Text>}
        </Stack>
      ))}
      {read.more === null ? null : <Button onPress={() => void more(read.more ?? 0)}>{t('text.more')}</Button>}
    </Stack>
  )
}

type Shown = { row: Row; shelf: Shelf; browsing: Browsing; queue: Queue }

function More({ row, shelf, browsing, queue, isStory, onStory }: Shown & { isStory: boolean; onStory: () => void }) {
  const t = useT()
  const [asking, setAsking] = useState<string | null>(null)
  const close = () => setAsking(null)
  const items = [
    { id: 'note', icon: 'note' as const, label: t('note.add') },
    { id: 'due', icon: 'clock' as const, label: t(row.due ? 'due.change' : 'due.set') },
    ...(row.due ? [{ id: 'undue', icon: 'trash' as const, label: t('due.remove') }] : []),
    { id: 'story', icon: 'list' as const, label: t(isStory ? 'story.hide' : 'story') },
    { id: 'export', icon: 'download' as const, label: t('export') },
    { id: 'away', icon: 'close' as const, label: t('away.take'), separator: true },
  ]
  const choose = (id: string) => {
    if (id === 'story') return onStory()
    if (id === 'away') return void queue.takeAway([row.id])
    if (id === 'undue') return void browsing.change('/deadlines', [row.id], { ...row.due, day: '' })
    setAsking(id)
  }
  return (
    <>
      <Menu label={t('more')} items={items} onChoose={choose} />
      <FileActions node={row.file} actions={['trash']} />
      <DueOf row={row} browsing={browsing} />
      {asking === 'due' ? <DueSetting ids={[row.id]} start={row.due ?? undefined} browsing={browsing} onClose={close} /> : null}
      {asking === 'note' ? <NoteSetting ids={[row.id]} browsing={browsing} onClose={close} /> : null}
      {asking === 'export' ? <Exporting ids={[row.id]} shelf={shelf} browsing={browsing} onClose={close} /> : null}
    </>
  )
}

export function About({ row, shelf, browsing, queue }: Shown) {
  const t = useT()
  const { fill } = useFormat()
  const said = useSaid()
  const { senderOf } = useFields(shelf)
  const [rule, setRule] = useState<Draft | null>(null)
  const [isUnlocking, setUnlocking] = useState(false)
  const [isStory, setStory] = useState(false)
  const trouble = said(row)
  const isInbox = shelf.wanted.show === 'open'
  const isOpen = isInbox || row.about.proposed.length > 0
  return (
    <Stack gap={4}>
      {trouble ? (
        <Callout tone={row.state === 'failed' || row.reason ? 'warning' : 'info'}>
          <Line gap={2} wrap>
            {trouble}
            {AGAIN.some((one) => one === row.reason) ? <Button onPress={() => void browsing.act.run('post', post('/again'), { ids: [row.id] })}>{t('again')}</Button> : null}
            {canUnlock(row) ? <Button onPress={() => setUnlocking(true)}>{t('unlock')}</Button> : null}
          </Line>
        </Callout>
      ) : null}
      {row.copies > 1 ? (
        <Callout tone="info">
          <Line gap={2} wrap>
            {fill('copies', { count: String(row.copies) })}
            <Button onPress={() => browsing.show({ ...NOTHING, show: 'twice' })}>{t('copies.show')}</Button>
          </Line>
        </Callout>
      ) : null}
      <Line gap={2} wrap>
        {isOpen ? <Button variant="filled" onPress={() => void queue.confirm([row.id])}>{t('confirm.all')}</Button> : null}
        {isInbox ? <Button onPress={() => void queue.setAside([row.id])}>{t('aside')}</Button> : null}
        <FileLink label={t('open')} node={Number(row.file)} name={row.name} variant={isOpen ? undefined : 'filled'} />
        {hasPages(row) ? <Button onPress={() => browsing.bind([row.id])}>{t('bind')}</Button> : null}
        <More key={row.id} row={row} shelf={shelf} browsing={browsing} queue={queue} isStory={isStory} onStory={() => setStory(!isStory)} />
      </Line>
      {row.about.proposed.length > 0 && !isInbox ? <Text tone="muted">{t('proposed.text')}</Text> : null}
      {row.about.doubted.length > 0 ? <Callout tone="warning">{`${t('proposed.doubted')}: ${row.about.doubted.map((field) => t(field)).join(', ')}`}</Callout> : null}
      <Fields key={`${row.id} ${row.about.checked}`} row={row} shelf={shelf} browsing={browsing} />
      <OwnValues key={`own ${row.id}`} row={row} shelf={shelf} browsing={browsing} />
      <NotesOf key={`notes ${row.id}`} row={row} shelf={shelf} browsing={browsing} isStory={isStory} />
      <FilingOf row={row} shelf={shelf} />
      <Button onPress={() => setRule({ ...BLANK, sender: senderOf(row) })}>{t('rule.from')}</Button>
      <Alike key={`alike ${row.id}`} row={row} shelf={shelf} browsing={browsing} />
      <Reading key={row.id} row={row} browsing={browsing} />
      {isUnlocking ? <Unlock row={row} browsing={browsing} onDone={() => (setUnlocking(false), browsing.refresh())} onClose={() => setUnlocking(false)} /> : null}
      {rule ? <Rule id={null} start={rule} shelf={shelf} browsing={browsing} onClose={() => setRule(null)} /> : null}
    </Stack>
  )
}

function Away({ row, browsing }: Shown) {
  const t = useT()
  return (
    <Stack gap={3}>
      <Text tone="muted">{t('away.text')}</Text>
      <Line gap={2} wrap>
        <Button variant="filled" onPress={() => void browsing.act.run('post', post('/away'), { ids: [row.id], on: false })}>{t('away.back')}</Button>
        <FileLink label={t('open')} node={Number(row.file)} name={row.name} />
      </Line>
    </Stack>
  )
}

export function Details(shown: Shown) {
  const t = useT()
  const { row, shelf, browsing } = shown
  const { titleOf } = useFields(shelf)
  return (
    <SidePanel label={titleOf(row)} onClose={() => browsing.setOpen(null)}>
      <Stack gap={4}>
        <List label={t('document')} tiles>
          <ListItem title={row.name} leading={[frontOf(row)]} trailing={[{ kind: 'place', file: row.file }]} />
        </List>
        {shelf.wanted.show === 'away' ? <Away {...shown} /> : <About {...shown} />}
      </Stack>
    </SidePanel>
  )
}
