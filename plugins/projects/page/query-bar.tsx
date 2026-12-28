import { Button, FileLink, Menu, Row, Spacer, Stack, Text, Toast, useNarrow, TextField, useState, type ComponentProps } from '@a-cloud/ui'
import { AskName } from './ask.tsx'
import { useOneCall, useRefusal } from './act.ts'
import { post, put, remove } from './generated.ts'
import { FilterDays } from './filter-days.tsx'
import type { Asking } from './asking.ts'
import { usePlural, useText } from './model.ts'
import { NarrowMenus } from './narrow-menus.tsx'
import { PAGE_ROWS } from './paging.ts'
import { ShareWith } from './share-with.tsx'
import { RECENT } from './suggest.ts'
import type { Config, FilterView, Found } from './types.ts'

const ARCHIVED = 'archived is not empty ORDER BY updated DESC'

type Opened = 'save' | 'days' | 'rename' | 'share' | null

type ReactNode = ComponentProps<'Row'>['children']

type QueryBarProps = { asking: Asking; where: { project: string; config?: Config }; found: Found; filters: FilterView[]; onImport?: () => void; around: (row: ReactNode) => ReactNode; children?: ReactNode }

function NameFilter({ filter, query, onDone, onClose }: { filter?: FilterView; query: string; onDone: () => void; onClose: () => void }) {
  const t = useText()
  const call = useOneCall()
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

export function QueryBar({ asking, where, found, filters, onImport, around, children }: QueryBarProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const plural = usePlural()
  const call = useOneCall()
  const [opened, setOpened] = useState<Opened>(null)
  const [said, setSaid] = useState('')
  const { read, isQuery, load } = asking
  const saved = filters.find((filter) => filter.query === found.q && found.q !== '')
  const done = () => {
    setOpened(null)
    void load(found.q)
  }
  const told = (days: number[]) => {
    setSaid(t(days.length === 0 ? 'prj.subscribe.ended' : 'prj.subscribe.started'))
    done()
  }
  const choose = async (id: string) => {
    if (id === 'archived') return void load(ARCHIVED)
    if (id === 'recent') return void load(RECENT)
    if (id === 'import') return onImport?.()
    if (id === 'written') return asking.onWriting()
    if (id === 'csv' || id === 'excel' || id === 'whole') return void load(found.q, id)
    if (id !== 'delete') return setOpened(id as Opened)
    if (saved) await call('delete', remove(`/filters/${saved.id}`))
    setSaid(t('prj.filter.deleted'))
    void load(found.q)
  }
  const canSave = found.q !== '' && !saved && found.error === null
  const items = [
    ...(canSave && isNarrow ? [{ id: 'save', label: t('prj.filter.save'), icon: 'plus' } as const] : []),
    { id: 'recent', label: t('prj.query.start.recent'), icon: 'clock' } as const,
    { id: 'archived', label: t('prj.list.archived'), icon: 'folder' } as const,
    { id: 'written', label: t('prj.query.write'), icon: 'edit', checked: isQuery, disabled: read.rest !== '' } as const,
    ...(onImport ? [{ id: 'import', label: t('prj.import.action'), icon: 'upload' } as const] : []),
    { id: 'excel', label: t('prj.export.excel'), icon: 'download' } as const,
    { id: 'csv', label: t('prj.export.action'), icon: 'download' } as const,
    { id: 'whole', label: t('prj.export.whole'), icon: 'download' } as const,
    ...(saved ? [{ id: 'days', label: t('prj.subscribe.action'), icon: 'bell', checked: (saved.days ?? []).length > 0 } as const] : []),
    ...(saved?.mine
      ? [
          { id: 'rename', label: t('prj.filter.renameAction'), icon: 'edit' } as const,
          { id: 'share', label: t('prj.filter.shareAction'), icon: 'people' } as const,
          { id: 'delete', label: t('prj.filter.delete'), icon: 'trash', danger: true, separator: true } as const,
        ]
      : []),
  ]
  return (
    <Stack gap={2}>
      {asking.isLong ? <TextField label={t('prj.query.label')} multiline value={found.q} onCommit={(next) => void load(next)} /> : null}
      {around(
        <Row gap={2} wrap={!isNarrow}>
          <NarrowMenus query={found.q} {...where} onQuery={(next) => void load(next)} />
          {found.error === null && found.page.total <= PAGE_ROWS ? <Text tone="muted">{plural('prj.query.results', found.page.total)}</Text> : null}
          <Spacer />
          <Row gap={2}>
            {canSave && !isNarrow ? <Button variant="outlined" onPress={() => setOpened('save')}>{t('prj.filter.save')}</Button> : null}
            {children}
            <Menu label={t('prj.actions')} icon="more" items={items} onChoose={(id) => void choose(id)} />
          </Row>
        </Row>,
      )}
      {found.error === null ? null : <Text tone="danger">{found.error}</Text>}
      {found.exported !== '' ? (
        <Row gap={2}>
          <Text>{t(found.page.total > MOST_EXPORTED ? 'prj.export.part' : 'prj.export.ready')}</Text>
          <FileLink label={found.exported} file={found.exported} />
          {found.exported === 'issues-all-fields.csv' ? <Text tone="muted">{t('prj.export.without')}</Text> : null}
        </Row>
      ) : null}
      {said === '' ? null : <Toast message={said} />}
      {opened === 'save' ? <NameFilter query={found.q} onDone={done} onClose={() => setOpened(null)} /> : null}
      {opened === 'rename' && saved ? <NameFilter filter={saved} query={found.q} onDone={done} onClose={() => setOpened(null)} /> : null}
      {opened === 'days' && saved ? <FilterDays filter={saved} onDone={told} onClose={() => setOpened(null)} /> : null}
      {opened === 'share' && saved ? <ShareWith kind="filter" id={saved.id} title={t('prj.filter.shareTitle', { name: saved.name })} onClose={() => setOpened(null)} /> : null}
    </Stack>
  )
}
