import { Button, Empty, Hotkey, Menu, Row, Select, Spacer, Table, Text, useEffect, useNarrow, useState, useFormat, useT, useVisit } from '@a-cloud/ui'
import { FromDirectory } from '../parts/Colleagues.tsx'
import { LabelTools } from '../parts/LabelTools.tsx'
import { PhoneList } from '../parts/PhoneList.tsx'
import { Selection, cleared } from '../parts/Selection.tsx'
import { COLUMNS, columnsOf, lineOf } from '../parts/table.ts'
import { Frame, type Place } from '../shared/Frame.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { Columns } from '../parts/Columns.tsx'
import { pageOf, short, turned, type Texts } from '../shared/format.ts'
import { listPath, rememberList, withQuery } from '../shared/paths.ts'
import { bookTitle, canWrite, type Colleague, type Found, type FrameData, type Query } from '../shared/types.ts'

type PeopleData = { frame: FrameData; query: Query; found: Found; colleagues: Colleague[] }

function placeOf(query: Query): { at: Place; chosen: string } {
  if (query.label !== '') return { at: 'label', chosen: query.label }
  if (query.book !== '') return { at: 'book', chosen: query.book }
  return { at: query.view === 'starred' || query.view === 'hidden' ? query.view : 'all', chosen: '' }
}

function Nobody({ frame, query }: Pick<PeopleData, 'frame' | 'query'>) {
  const t = useT()
  const { fill } = useFormat()
  const visit = useVisit()
  const go = (path: string) => () => void visit('get', path)
  if (query.q !== '')
    return (
      <Empty icon="search" title={fill('empty.search', { q: short(query.q, 200) })}>
        <Row gap={2} align="start" wrap>
          <Button onPress={go(cleared(query))}>{t('search.clear')}</Button>
          <Button variant="filled" onPress={go(withQuery('/new', { name: query.q }))}>
            {fill('person.new.named', { name: short(query.q, 100) })}
          </Button>
        </Row>
      </Empty>
    )
  if (query.view === 'hidden') return <Empty icon="people" title={t('empty.hidden')} body={t('empty.hidden.body')} />
  if (query.view === 'starred') return <Empty icon="star" title={t('empty.starred')} body={t('empty.starred.body')} />
  if (query.label !== '') return <Empty icon="tag" title={t('empty.label')} body={t('empty.label.body')} />
  if (frame.books.some((book) => book.id === query.book && !canWrite(book))) return <Empty icon="people" title={t('empty.all')} />
  return (
    <Empty icon="people" title={t('empty.all')} body={t('empty.all.body')}>
      <Row gap={2} align="start" wrap>
        <Button variant="filled" onPress={go('/new')}>
          {t('person.new')}
        </Button>
        <Button onPress={go('/exchange')}>{t('import')}</Button>
      </Row>
    </Empty>
  )
}

function Letters({ found, onGo }: { found: Found; onGo: (page: number) => void }) {
  const t = useT()
  if (found.letters.length < 2) return null
  const options = [{ value: '', label: t('letters.short') }, ...found.letters.map(({ letter, page }) => ({ value: `${page}`, label: letter }))]
  return <Select compact label={t('letters')} value="" options={options} onChange={(page) => (page === '' ? undefined : onGo(Number(page)))} />
}

function View({ frame, query, act, onChoose }: { frame: FrameData; query: Query; act: Act; onChoose?: () => void }) {
  const t = useT()
  const visit = useVisit()
  const { prefs } = frame
  const [arranging, arrange] = useState(false)
  const set = (changes: Partial<typeof prefs>) => void act.run('put', '/prefs', { ...prefs, ...changes })
  const choose = (item: string) => {
    if (item === 'select') return onChoose?.()
    if (item === 'arrange') return arrange(true)
    if (item === 'print') return void visit('get', withQuery('/print', { q: query.q, label: query.label, book: query.book, view: query.view }))
    if (item === 'export') return void visit('get', withQuery('/exchange', { label: query.label, book: query.book }))
    if (item === 'hidden') return void visit('get', '/?view=hidden')
    if (item === 'first' || item === 'last') return set({ sort: item })
    set({ columns: prefs.columns.includes(item) ? prefs.columns.filter((one) => one !== item) : [...prefs.columns, item] })
  }
  const columns = [
    ...COLUMNS.map((key, index) => ({ id: key, label: t(`column.${key}`), checked: prefs.columns.includes(key), separator: index === 0 })),
    { id: 'arrange', label: t('columns.arrange'), separator: true },
  ]
  const items = [
    ...(onChoose ? [{ id: 'select', label: t('select') }] : []),
    { id: 'first', label: t('sort.first'), checked: prefs.sort === 'first' },
    { id: 'last', label: t('sort.last'), checked: prefs.sort === 'last' },
    ...(onChoose ? [] : columns),
    { id: 'hidden', label: t('nav.hidden') },
    { id: 'export', label: t('export'), icon: 'download' as const, separator: true },
    { id: 'print', label: t('print'), icon: 'print' as const },
  ]
  return (
    <>
      <Menu label={t('view')} icon={onChoose ? 'more' : 'columns'} items={items} onChoose={choose} />
      {arranging ? <Columns chosen={prefs.columns} onChange={(columns) => set({ columns })} onClose={() => arrange(false)} /> : null}
    </>
  )
}

function RowKeys({ id, onSelect, onStar }: { id: number; onSelect: () => void; onStar: () => void }) {
  const t = useT()
  const visit = useVisit()
  return (
    <>
      <Hotkey keys="x" label={t('keys.select')} onPress={onSelect} />
      <Hotkey keys="enter" label={t('keys.open')} onPress={() => void visit('get', `/c/${id}`)} />
      <Hotkey keys="s" label={t('star')} onPress={onStar} />
    </>
  )
}

function placeName(t: Texts, frame: FrameData, { at, chosen }: { at: Place; chosen: string }): string {
  const book = frame.books.find((one) => at === 'book' && one.id === chosen)
  if (book) return bookTitle(book)
  if (at === 'hidden') return t('nav.hidden')
  return chosen === '' ? t(at === 'starred' ? 'nav.starred' : 'nav.all') : chosen
}

export function People({ frame, query, found, colleagues }: PeopleData) {
  const t = useT()
  const { fill, count } = useFormat()
  const act = useAct()
  const visit = useVisit()
  const [ids, setIds] = useState<number[]>([])
  const isPhone = useNarrow()
  const [isAsked, setAsked] = useState(false)
  const isChoosing = isAsked || ids.length > 0
  const [cursor, setCursor] = useState(-1)
  const select = (next: number[]) => {
    setIds(next)
    setAsked(false)
  }
  const { at, chosen } = placeOf(query)
  const { prefs } = frame
  const writable = new Set(frame.books.filter(canWrite).map((book) => book.id))
  rememberList(listPath(query))
  const go = (changes: Partial<Query>) => void visit('get', listPath({ ...query, ...changes }))
  useEffect(() => {
    select([])
    setCursor(-1)
  }, [query.label, query.book, query.view, query.q])
  const place = placeName(t, frame, { at, chosen })
  const current = found.rows[cursor]
  const step = (by: number) => () => setCursor(Math.max(0, Math.min(found.rows.length - 1, cursor + by)))
  const toggle = (id: number) => select(ids.includes(id) ? ids.filter((one) => one !== id) : [...ids, id])
  const onAction = ({ row, action }: { row: string; action: string }) => {
    const id = Number(row)
    if (action === 'edit') return void visit('get', `/c/${id}/edit`)
    if (action === 'delete') return void act.run('post', '/delete', { ids: [id] }).then((done) => (done ? setIds((all) => all.filter((one) => one !== id)) : undefined))
    void act.set('/star', { ids: [id], on: !found.rows.find((one) => one.id === id)?.starred })
  }
  const shownIds = new Set(found.rows.map((row) => String(row.id)))
  const sought = query.q === '' ? place : fill('search.in', { place, q: short(query.q, 200) })
  const heading = found.total > 0 ? `${sought} (${count(found.total)})` : sought
  return (
    <Frame title={place} heading={heading} frame={frame} at={at} act={act} chosen={chosen} here={listPath(query)} query={query} actions={at === 'label' ? <LabelTools key={chosen} name={chosen} count={found.total} act={act} /> : null}>
      <Selection frame={frame} query={query} rows={found.rows} total={found.total} ids={ids} act={act} onSelect={select}>
        <Row gap={2} align="between">
          {isAsked ? <Text tone="muted">{t('select.hint')}</Text> : <Letters found={found} onGo={(page) => go({ page })} />}
          <Spacer />
          {isAsked ? <Button onPress={() => select([])}>{t('cancel')}</Button> : <View frame={frame} query={query} act={act} onChoose={isPhone ? () => setAsked(true) : undefined} />}
        </Row>
      </Selection>
      {found.rows.length === 0 ? (
        <Nobody frame={frame} query={query} />
      ) : isPhone ? (
        <PhoneList label={place} found={found} ids={ids} isChoosing={isChoosing} writable={writable} onToggle={toggle} onUnstar={(id) => onAction({ row: String(id), action: 'star' })} onPage={(page) => go({ page })} />
      ) : (
        <Table
          label={place}
          columns={columnsOf(t, prefs.columns)}
          rows={found.rows.map((row) => lineOf(t, row, prefs.columns, writable.has(row.book)))}
          sort={{ column: 'name', descending: false }}
          selectable
          selected={ids.map(String).filter((id) => shownIds.has(id))}
          current={current ? String(current.id) : undefined}
          page={pageOf(found, 100)}
          onSelect={(chosenRows) => select([...ids.filter((id) => !shownIds.has(String(id))), ...chosenRows.map(Number)])}
          onAction={onAction}
          onPage={(way) => go({ page: turned(found.page, way) })}
        />
      )}
      <FromDirectory people={colleagues} />
      <Hotkey keys="j" label={t('keys.next')} onPress={step(1)} />
      <Hotkey keys="k" label={t('keys.previous')} onPress={step(-1)} />
      <Hotkey keys="a" label={t('keys.all')} onPress={() => select(found.rows.map((row) => row.id))} />
      {current ? <RowKeys id={current.id} onSelect={() => toggle(current.id)} onStar={() => onAction({ row: String(current.id), action: 'star' })} /> : null}
      {ids.length > 0 ? <Hotkey keys="escape" label={t('selection.clear')} onPress={() => select([])} /> : null}
    </Frame>
  )
}
