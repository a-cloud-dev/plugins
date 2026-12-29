import { AppHeader, Button, Empty, FileField, IconButton, List, ListItem, Menu, Row, Section, Select, SelectionBar, Spacer, Text, useEffect, useFormat, useNarrow, useRef, useState, useT, useVisit } from '@a-cloud/ui'
import { LabelPages } from '../dialogs/LabelPages.tsx'
import { Relocate } from '../dialogs/Relocate.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { named } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { merged, useSeveral, type Several } from '../shared/several.ts'
import { reaches, type FrameData, type Space } from '../shared/types.ts'

type Filter = { q: string; sort: string; count: number | null }
type PageRow = { id: number; title: string; emoji: string; above: string | null; editor: string | null; edited_at: string | null; labels: string | null }
type Opened = 'move' | 'label' | null
export type SpacePagesData = { frame: FrameData; filter: Filter; rows: PageRow[]; more: boolean }

const SORTS = ['title', 'new', 'old']
const PAUSE = 200
const STEP = 200
const MOST = 1000

function Import({ space, onDone }: { space: Space; onDone: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const visit = useVisit()
  const [error, setError] = useState<string | undefined>()
  const [files, setFiles] = useState<readonly { id: string }[]>([])
  const [busy, setBusy] = useState(false)
  const send = async () => {
    setBusy(true)
    const [failure] = Object.values(await visit('post', `/spaces/${space.key}/import`, {}, { files: files.map((file) => file.id) }))
    setBusy(false)
    setError(failure)
    if (failure === undefined) onDone()
  }
  return (
    <Section title={t('import')} hint={t('import.help')}>
      <FileField label={t('import.files')} accept=".zip,.docx,.md,.markdown,.txt,.html,.htm" multiple error={error} onChange={setFiles} />
      <Row gap={2}>
        <Button variant="filled" disabled={busy || files.length === 0} onPress={() => void send()}>
          {files.length > 1 ? fill('import.many', { n: files.length }) : t('import')}
        </Button>
        <Button onPress={onDone}>{t('cancel')}</Button>
      </Row>
    </Section>
  )
}

function Header({ space, act, onImport }: { space: Space; act: Act; onImport?: () => void }) {
  const t = useT()
  const visit = useVisit()
  const mark = (name: string, on: boolean) => void act.run('put', `/spaces/${space.key}/marks/${name}`, { on })
  const items = [
    { id: 'link', label: t('page.link'), icon: 'link' as const, copy: `/spaces/${space.key}` },
    { id: 'export', label: t('space.export'), icon: 'download' as const },
    ...(onImport ? [{ id: 'import', label: t('import'), icon: 'plus' as const }] : []),
  ]
  const choose = (id: string) => {
    if (id === 'export') void visit('get', `/spaces/${space.key}/export`)
    if (id === 'import') onImport?.()
  }
  return (
    <AppHeader title={named(space.emoji, space.name)} colour={space.emoji === '' ? space.colour : undefined}>
      <Spacer />
      <IconButton icon="star" label={t(space.starred ? 'space.unstar' : 'space.star')} pressed={space.starred} onPress={() => mark('star', !space.starred)} />
      <IconButton icon="bell" label={t(space.watching ? 'space.unwatch' : 'space.watch')} pressed={space.watching} onPress={() => mark('watch', !space.watching)} />
      <Menu label={t('space.menu')} icon="more" items={items} onChoose={choose} />
    </AppHeader>
  )
}

function useFilter(base: string, filter: Filter) {
  const visit = useVisit()
  const [asked, setAsked] = useState(filter)
  const shown = useRef(filter)
  const path = `${base}?q=${encodeURIComponent(asked.q)}&sort=${asked.sort}${asked.count === null ? '' : `&count=${asked.count}`}`
  useEffect(() => {
    if (asked === shown.current) return undefined
    const timer = setTimeout(() => {
      shown.current = asked
      void visit('get', path, undefined, { only: ['rows', 'more', 'filter'], background: true })
    }, PAUSE)
    return () => clearTimeout(timer)
  }, [asked])
  return { asked, path, change: (changes: Partial<Filter>) => setAsked({ ...asked, ...changes }) }
}

type BarProps = { chosen: string[]; rows: PageRow[]; several: Several; sort: string; onSort: (sort: string) => void; onChoose: (chosen: string[]) => void; onOpen: (open: Opened) => void }

function Bar({ chosen, rows, several, sort, onSort, onChoose, onOpen }: BarProps) {
  const t = useT()
  const order = <Select label={t('files.sort')} compact value={sort || 'title'} onChange={(value) => onSort(value === 'title' ? '' : value)} options={SORTS.map((value) => ({ value, label: t(`several.sort.${value}`) }))} />
  return (
    <SelectionBar count={chosen.length} total={rows.length} onAll={() => onChoose(rows.map((row) => String(row.id)))} onClear={() => onChoose([])} resting={order}>
      {chosen.length === 0 ? null : (
        <>
          <Button disabled={several.busy} onPress={() => onOpen('move')}>{t('several.go')}</Button>
          <Button disabled={several.busy} onPress={() => onOpen('label')}>{t('labels')}</Button>
          <Button disabled={several.busy} onPress={() => void several.change({ action: 'archived' })}>{t('page.archive')}</Button>
          <Button disabled={several.busy} onPress={() => void several.change({ action: 'trashed' })}>{t('page.trash')}</Button>
        </>
      )}
    </SelectionBar>
  )
}

type RowsProps = { rows: PageRow[]; chosen: string[]; canChange: boolean; onChoose: (chosen: string[]) => void }

function Rows({ rows, chosen, canChange, onChoose }: RowsProps) {
  const t = useT()
  const { fill, when } = useFormat()
  const shown = rows.map((row) => String(row.id))
  const isNarrow = useNarrow()
  const edited = (row: PageRow) => (row.edited_at === null ? undefined : when(row.edited_at))
  const about = (row: PageRow) => [row.above === null ? '' : fill('several.under', { title: row.above || t('untitled') }), isNarrow ? edited(row) : row.editor, row.labels].filter(Boolean).join(' · ')
  return (
    <List label={t('nav.all')} id="pages" selectable={canChange} selected={canChange ? chosen.filter((id) => shown.includes(id)) : undefined} onSelect={(ticked) => onChoose(merged(chosen, shown, [...ticked]))}>
      {rows.map((row) => (
        <ListItem
          key={row.id}
          id={String(row.id)}
          title={named(row.emoji, row.title || t('untitled'))}
          description={about(row)}
          meta={isNarrow ? undefined : edited(row)}
          to={`/pages/${row.id}`}
        />
      ))}
    </List>
  )
}

export function SpacePages({ frame, filter, rows, more }: SpacePagesData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [importing, setImporting] = useState(false)
  const [chosen, setChosen] = useState<string[]>([])
  const [open, setOpen] = useState<Opened>(null)
  const { space } = frame
  const { asked, path, change } = useFilter(`/spaces/${space?.key}/pages`, filter)
  const several = useSeveral(chosen, act, path, () => {
    setOpen(null)
    setChosen([])
  })
  if (!space) return null
  const canChange = reaches(space.role, 'edit') && !space.archived
  const add = () => void act.run('post', '/pages', { space: space.id, parent: null, title: '', template: '' })
  const search = (text: string) => void visit('get', `/search?q=${encodeURIComponent(text)}&space=${encodeURIComponent(space.key)}`)
  const bar = { chosen, rows, several, sort: asked.sort, onSort: (sort: string) => change({ sort }), onChoose: setChosen, onOpen: setOpen }
  return (
    <Frame title={t('nav.all')} frame={frame} at="pages" act={act} finder={{ value: asked.q, placeholder: t('several.filter'), onType: (q) => change({ q }), onEnter: search }}>
      <Header space={space} act={act} onImport={canChange ? () => setImporting(true) : undefined} />
      {importing ? <Import space={space} onDone={() => setImporting(false)} /> : null}
      {rows.length === 0 && asked.q === '' ? (
        <Empty icon="note" title={t('pages.empty')} body={canChange ? t('pages.empty.body') : undefined}>
          {canChange ? <Button variant="filled" onPress={add}>{t('page.new')}</Button> : null}
        </Empty>
      ) : (
        <>
          <Bar {...bar} />
          {rows.length === 0 ? <Empty icon="search" title={t('several.empty')} /> : <Rows rows={rows} chosen={chosen} canChange={canChange} onChoose={setChosen} />}
        </>
      )}
      {more && rows.length < MOST ? <Button onPress={() => change({ count: rows.length + STEP })}>{t('search.more')}</Button> : null}
      {more && rows.length >= MOST ? <Text tone="muted">{t('several.more')}</Text> : null}
      {open === 'label' ? <LabelPages count={chosen.length} several={several} onClose={() => setOpen(null)} /> : null}
      {open === 'move' ? <Relocate kind="move" page={0} several={{ ...several, count: chosen.length }} space={space} spaces={frame.spaces.filter((one) => reaches(one.role, 'edit'))} act={act} onClose={() => setOpen(null)} /> : null}
    </Frame>
  )
}
