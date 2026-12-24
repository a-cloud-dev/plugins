import { Button, FileLink, Menu, Row, Spacer, Stack, Text, Toast, useCall, useNarrow, useRemember, useState, type ComponentProps } from '@a-cloud/ui'
import { AskName } from './ask.tsx'
import { useRefusal, useTurn } from './act.ts'
import { listAddress } from './address.ts'
import { post, put, remove } from './generated.ts'
import { useAimed } from './aim.ts'
import { usePlural, useText } from './model.ts'
import { NarrowMenus } from './narrow-menus.tsx'
import { isWritten, readQuery, writeQuery } from './narrowing.ts'
import { QuerySearch } from './page-search.tsx'
import { useKnown } from './picks.ts'
import { ShareWith } from './share-with.tsx'
import { starters, suggest, type Suggestion } from './suggest.ts'
import type { Config, FilterView, Found } from './types.ts'

const ARCHIVED = 'archived is not empty ORDER BY updated DESC'

type Opened = 'save' | 'rename' | 'share' | null

type QueryBarProps = { path: string; found: Found; filters: FilterView[]; project?: string; config?: Config; onImport?: () => void; children?: ComponentProps<'Row'>['children'] }

function NameFilter({ filter, query, onDone, onClose }: { filter?: FilterView; query: string; onDone: () => void; onClose: () => void }) {
  const t = useText()
  const call = useCall()
  const refusal = useRefusal()
  const [error, setError] = useState('')
  const submit = async (name: string) => {
    const body = { filter: { name, query } }
    const { errors } = filter ? await call('put', put(`/filters/${filter.id}`), body) : await call('post', post('/filters'), body)
    const first = refusal(errors)
    if (first !== undefined) return setError(first)
    onDone()
  }
  return <AskName title={t(filter ? 'prj.filter.rename' : 'prj.filter.save')} label={t('prj.filter.name')} start={filter?.name} error={error} onSave={(name) => void submit(name)} onClose={onClose} />
}

const MOST_EXPORTED = 5000

export function QueryBar({ path, found, filters, project = '', config, onImport, children }: QueryBarProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const plural = usePlural()
  const visit = useTurn()
  const call = useCall()
  const [typed, setTyped] = useState({ base: '', isQuery: false, text: '' })
  const [taken, setTaken] = useState(0)
  const aimed = useAimed()
  const [opened, setOpened] = useState<Opened>(null)
  const [said, setSaid] = useState('')
  const [writing, setWriting] = useRemember(false, 'list.written')
  const read = readQuery(found.q)
  const isQuery = writing || read.rest !== ''
  const start = isQuery ? found.q : read.words
  const text = typed.base === found.q && typed.isQuery === isQuery ? typed.text : start
  const type = (next: string) => setTyped({ base: found.q, isQuery, text: next })
  const known = useKnown(project, text !== start && (isQuery || isWritten(text)))
  const saved = filters.find((filter) => filter.query === found.q && found.q !== '')
  const load = (q: string, exported: 'csv' | 'excel' | '' = '') => visit('get', listAddress(path, { q, exported }))
  const submit = (next: string) => {
    if (isQuery) return void load(next)
    const own = readQuery(next)
    const chosen = Object.fromEntries(Object.entries(read.chosen).map(([field, values]) => [field, own.chosen[field as 'status'].length > 0 ? own.chosen[field as 'status'] : values])) as typeof read.chosen
    void load(writeQuery({ ...own, chosen, order: own.order || read.order }))
  }
  const done = () => {
    setOpened(null)
    void load(found.q)
  }
  const choose = async (id: string) => {
    if (id === 'archived') return void load(ARCHIVED)
    if (id === 'import') return onImport?.()
    if (id === 'written') return setWriting(!writing)
    if (id === 'csv' || id === 'excel') return void load(found.q, id)
    if (id !== 'delete') return setOpened(id as Opened)
    if (saved) await call('delete', remove(`/filters/${saved.id}`))
    setSaid(t('prj.filter.deleted'))
    void load(found.q)
  }
  const items = [
    { id: 'written', label: t('prj.query.write'), icon: 'edit', checked: isQuery, disabled: read.rest !== '' } as const,
    ...(onImport ? [{ id: 'import', label: t('prj.import.action'), icon: 'upload' } as const] : []),
    { id: 'excel', label: t('prj.export.excel'), icon: 'download' } as const,
    { id: 'csv', label: t('prj.export.action'), icon: 'download' } as const,
    { id: 'archived', label: t('prj.list.archived'), icon: 'folder' } as const,
    ...(saved?.mine
      ? [
          { id: 'rename', label: t('prj.filter.renameAction'), icon: 'edit' } as const,
          { id: 'share', label: t('prj.filter.shareAction'), icon: 'people' } as const,
          { id: 'delete', label: t('prj.filter.delete'), icon: 'trash', danger: true, separator: true } as const,
        ]
      : []),
  ]
  const hints = text === start || !(isQuery || isWritten(text)) ? [] : suggest(text, { config, known })
  const take = (hint: Suggestion) => {
    type(hint.text)
    setTaken(taken + 1)
  }
  const canSave = found.q !== '' && !saved && found.error === null
  return (
    <Stack gap={2}>
      <Row gap={2} wrap={!isNarrow}>
        <QuerySearch key={`${taken}-${aimed}`} wide={isQuery} autoFocus={taken + aimed > 0} label={t('prj.query.label')} placeholder={t(isQuery ? 'prj.query.placeholder' : 'prj.nav.search')} value={text} onChange={type} onSubmit={submit} />
        <NarrowMenus query={found.q} project={project} config={config} onQuery={(next) => void load(next)} />
        {isNarrow ? null : <Spacer />}
        {canSave ? <Button variant="outlined" onPress={() => setOpened('save')}>{t('prj.filter.save')}</Button> : null}
        <Menu label={t('prj.more')} icon="more" items={items} onChoose={(id) => void choose(id)} />
      </Row>
      <Row gap={2} wrap>
        {found.error === null ? <Text tone="muted">{plural('prj.query.results', found.page.total)}</Text> : null}
        {found.q === '' && !isNarrow ? starters(t).map((hint) => <Button key={hint.text} variant="text" onPress={() => void load(hint.text.trim())}>{hint.label}</Button>) : null}
        <Spacer />
        {children}
      </Row>
      {hints.length > 0 ? (
        <Row gap={1} wrap>
          {hints.map((hint) => <Button key={hint.text} variant="outlined" onPress={() => take(hint)}>{hint.label}</Button>)}
        </Row>
      ) : null}
      {found.error === null ? null : <Text tone="danger">{found.error}</Text>}
      {found.exported !== '' ? (
        <Row gap={2}>
          <Text>{t(found.page.total > MOST_EXPORTED ? 'prj.export.part' : 'prj.export.ready')}</Text>
          <FileLink label={found.exported} file={found.exported} />
        </Row>
      ) : null}
      {said === '' ? null : <Toast message={said} />}
      {opened === 'save' ? <NameFilter query={found.q} onDone={done} onClose={() => setOpened(null)} /> : null}
      {opened === 'rename' && saved ? <NameFilter filter={saved} query={found.q} onDone={done} onClose={() => setOpened(null)} /> : null}
      {opened === 'share' && saved ? <ShareWith kind="filter" id={saved.id} title={t('prj.filter.shareTitle', { name: saved.name })} onClose={() => setOpened(null)} /> : null}
    </Stack>
  )
}
