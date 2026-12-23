import { Button, FileLink, Menu, Row, SearchField, Spacer, Stack, Text, Toast, useCall, useState } from '@a-cloud/ui'
import { AskName } from './ask.tsx'
import { useRefusal, useTurn } from './act.ts'
import { listAddress } from './address.ts'
import { post, put, remove } from './generated.ts'
import { usePlural, useText } from './model.ts'
import { useKnown } from './picks.ts'
import { ShareWith } from './share-with.tsx'
import { starters, suggest, type Suggestion } from './suggest.ts'
import type { Config, FilterView, Found } from './types.ts'

const FITTING = 24
const ARCHIVED = 'archived is not empty ORDER BY updated DESC'

type Opened = 'save' | 'rename' | 'share' | null

type QueryBarProps = { path: string; found: Found; filters: FilterView[]; project?: string; config?: Config }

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

export function QueryBar({ path, found, filters, project = '', config }: QueryBarProps) {
  const t = useText()
  const plural = usePlural()
  const visit = useTurn()
  const call = useCall()
  const [typed, setTyped] = useState({ base: found.q, text: found.q })
  const [taken, setTaken] = useState(0)
  const [opened, setOpened] = useState<Opened>(null)
  const [said, setSaid] = useState('')
  const text = typed.base === found.q ? typed.text : found.q
  const known = useKnown(project, text !== found.q)
  const saved = filters.find((filter) => filter.query === found.q && found.q !== '')
  const load = (q: string, exported = false) => visit('get', listAddress(path, { q, exported }))
  const done = () => {
    setOpened(null)
    void load(found.q)
  }
  const choose = async (id: string) => {
    if (id === 'archived') return void load(ARCHIVED)
    if (id === 'export') return void load(found.q, true)
    if (id !== 'delete') return setOpened(id as Opened)
    if (saved) await call('delete', remove(`/filters/${saved.id}`))
    setSaid(t('prj.filter.deleted'))
    void load(found.q)
  }
  const items = [
    { id: 'export', label: t('prj.export.action'), icon: 'download' } as const,
    { id: 'archived', label: t('prj.list.archived'), icon: 'folder' } as const,
    ...(saved?.mine
      ? [
          { id: 'rename', label: t('prj.filter.renameAction'), icon: 'edit' } as const,
          { id: 'share', label: t('prj.filter.shareAction'), icon: 'people' } as const,
          { id: 'delete', label: t('prj.filter.delete'), icon: 'trash', danger: true, separator: true } as const,
        ]
      : []),
  ]
  const hints = text === '' ? starters(t) : text === found.q ? [] : suggest(text, { config, known })
  const isWhole = (hint: Suggestion) => text === '' && !hint.text.endsWith('= ')
  const take = (hint: Suggestion) => {
    if (isWhole(hint)) return void load(hint.text.trim())
    setTyped({ base: found.q, text: hint.text })
    setTaken(taken + 1)
  }
  const canSave = found.q !== '' && !saved && found.error === null
  return (
    <Stack gap={2}>
      <Row gap={2}>
        <SearchField key={taken} autoFocus={taken > 0} label={t('prj.query.label')} placeholder={t('prj.query.placeholder')} value={text} onChange={(next) => setTyped({ base: found.q, text: next })} onSubmit={(next) => void load(next)} />
        {found.error === null ? <Text tone="muted">{plural('prj.query.results', found.page.total)}</Text> : null}
        <Spacer />
        {canSave ? <Button variant="outlined" onPress={() => setOpened('save')}>{t('prj.filter.save')}</Button> : null}
        <Menu label={t('prj.more')} icon="more" items={items} onChoose={(id) => void choose(id)} />
      </Row>
      {found.q.length > FITTING ? <Text tone="muted">{found.q.slice(0, 500)}</Text> : null}
      {hints.length > 0 ? (
        <Row gap={1} wrap>
          {hints.map((hint) => <Button key={hint.text} variant="outlined" onPress={() => take(hint)}>{hint.label}</Button>)}
        </Row>
      ) : null}
      {found.error === null ? null : <Text tone="danger">{found.error}</Text>}
      {found.exported ? (
        <Row gap={2}>
          <Text>{t('prj.export.ready')}</Text>
          <FileLink label="issues.csv" file="issues.csv" />
        </Row>
      ) : null}
      {said === '' ? null : <Toast message={said} />}
      {opened === 'save' ? <NameFilter query={found.q} onDone={done} onClose={() => setOpened(null)} /> : null}
      {opened === 'rename' && saved ? <NameFilter filter={saved} query={found.q} onDone={done} onClose={() => setOpened(null)} /> : null}
      {opened === 'share' && saved ? <ShareWith kind="filter" id={saved.id} title={t('prj.filter.shareTitle', { name: saved.name })} onClose={() => setOpened(null)} /> : null}
    </Stack>
  )
}
