import { AppHeader, Button, Callout, Empty, List, ListItem, Row, Select, Spacer, Text, useEffect, useRef, useState, useT, useVisit } from '@a-cloud/ui'
import { LabelPages } from '../dialogs/LabelPages.tsx'
import { Relocate } from '../dialogs/Relocate.tsx'
import { useAct } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { fill, named, when } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { reaches, type FrameData } from '../shared/types.ts'

type Filter = { q: string; sort: string }
type ChoiceRow = { id: number; title: string; emoji: string; above: string | null; editor: string | null; edited_at: string | null; labels: string | null }
type Asked = 'move' | 'label' | 'archived' | 'trashed' | null
export type SeveralPagesData = { frame: FrameData; filter: Filter; rows: ChoiceRow[]; more: boolean }

const SORTS = ['title', 'new', 'old']

export const merged = (before: string[], shown: string[], ticked: string[]): string[] => [...before.filter((id) => !shown.includes(id)), ...ticked]

function useFilter(base: string, filter: Filter) {
  const visit = useVisit()
  const [asked, setAsked] = useState(filter)
  const shown = useRef(filter)
  useEffect(() => {
    if (asked.q === shown.current.q && asked.sort === shown.current.sort) return undefined
    const timer = setTimeout(() => {
      shown.current = asked
      void visit('get', `${base}?q=${encodeURIComponent(asked.q)}&sort=${asked.sort}`, undefined, { only: ['rows', 'more', 'filter'], background: true })
    }, 200)
    return () => clearTimeout(timer)
  }, [asked])
  return { asked, change: (changes: Partial<Filter>) => setAsked({ ...asked, ...changes }) }
}

export function SeveralPages({ frame, filter, rows, more }: SeveralPagesData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [chosen, setChosen] = useState<string[]>([])
  const [open, setOpen] = useState<Asked>(null)
  const { asked, change } = useFilter(`/spaces/${frame.space?.key}/several`, filter)
  const { space } = frame
  if (!space) return null
  const shown = rows.map((row) => String(row.id))
  const count = chosen.length
  const finish = () => {
    setOpen(null)
    setChosen([])
  }
  const setState = async (action: 'archived' | 'trashed') => {
    if (await act.run('post', '/several', { pages: chosen.map(Number), action }, t(`several.${action}`))) finish()
  }
  const about = (row: ChoiceRow) => [row.above === null ? '' : fill(t('several.under'), { title: row.above || t('untitled') }), row.editor ?? '', row.labels ?? ''].filter(Boolean).join(' · ')
  const buttons = [
    { id: 'move' as const, label: t('several.go') },
    { id: 'label' as const, label: t('labels') },
    { id: 'archived' as const, label: t('page.archive') },
    { id: 'trashed' as const, label: t('page.trash') },
  ]
  return (
    <Frame title={t('several')} frame={frame} at="pages" act={act} finder={{ value: asked.q, placeholder: t('several.filter'), onType: (q) => change({ q }) }}>
      <AppHeader title={t('several')}>
        <Spacer />
        <Button onPress={() => void visit('get', `/spaces/${space.key}/pages`)}>{t('nav.all')}</Button>
      </AppHeader>
      <Row gap={2} wrap>
        <Select label={t('files.sort')} compact value={asked.sort || 'title'} onChange={(sort) => change({ sort: sort === 'title' ? '' : sort })} options={SORTS.map((value) => ({ value, label: t(`several.sort.${value}`) }))} />
        {buttons.map(({ id, label }) => (
          <Button key={id} disabled={count === 0 || act.busy} onPress={() => setOpen(id)}>
            {label}
          </Button>
        ))}
        <Text tone="muted">{count === 0 ? t('several.chosen.none') : fill(t('several.chosen'), { n: count })}</Text>
        {count === 0 ? null : <Button variant="text" onPress={finish}>{t('several.clear')}</Button>}
      </Row>
      {open === 'archived' || open === 'trashed' ? (
        <Callout tone="warning">
          <Confirm question={fill(t(`several.sure.${open}`), { n: count })} action={buttons.find(({ id }) => id === open)?.label ?? ''} harmless={open === 'archived'} busy={act.busy} onConfirm={() => void setState(open)} onCancel={() => setOpen(null)} />
        </Callout>
      ) : null}
      {rows.length === 0 ? (
        <Empty icon="note" title={t('several.empty')} />
      ) : (
        <List label={t('several')} id="pages" selectable selected={chosen.filter((id) => shown.includes(id))} onSelect={(ticked) => setChosen(merged(chosen, shown, [...ticked]))}>
          {rows.map((row) => (
            <ListItem key={row.id} id={String(row.id)} title={named(row.emoji, row.title || t('untitled'))} description={about(row)} meta={row.edited_at === null ? undefined : when(t, row.edited_at)} to={`/pages/${row.id}`} />
          ))}
        </List>
      )}
      {more ? <Text tone="muted">{t('several.more')}</Text> : null}
      {open === 'label' ? <LabelPages pages={chosen} act={act} onClose={() => setOpen(null)} /> : null}
      {open === 'move' ? <Relocate kind="move" page={0} many={chosen} space={space} spaces={frame.spaces.filter((one) => reaches(one.role, 'edit'))} act={act} onDone={() => setChosen([])} onClose={() => setOpen(null)} /> : null}
    </Frame>
  )
}
