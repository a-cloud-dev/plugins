import { AppHeader, Empty, List, ListItem, Row, SearchField, Select, ToggleChip, useEffect, useRef, useState, useT, useVisit } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { fill, named, when } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import type { FrameData } from '../shared/types.ts'

type Filter = { q: string; space: string; label: string; author: string; days: string; titles: string; kind: string; under: string }
type Hit = { id: number; title: string; emoji: string; space: string; file: string | null; excerpt: string; editor: string | null; edited_at: string | null }
export type SearchData = { frame: FrameData; filter: Filter; place: { id: number; title: string } | null; hits: Hit[]; labels: string[]; editors: { id: string; name: string }[] }

const DAYS = ['1', '7', '30', '365']

type Option = { value: string; label: string }

const parts = (chosen: string): string[] => chosen.split(',').filter(Boolean)
const added = (chosen: string, value: string): string => (value === '' ? '' : [...new Set([...parts(chosen), value])].join(','))
const without = (chosen: string, value: string): string => parts(chosen).filter((one) => one !== value).join(',')
const left = (chosen: string, options: Option[]): Option[] => options.filter((option) => !parts(chosen).includes(option.value))

const address = (filter: Filter): string => {
  const set = Object.entries(filter).filter(([, value]) => value !== '')
  return `/search?${set.map(([key, value]) => `${key}=${encodeURIComponent(value)}`).join('&')}`
}

export function Search({ frame, filter, place, hits, labels, editors }: SearchData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [asked, setAsked] = useState(filter)
  const shown = useRef(address(filter))
  const search = (next: Filter) => {
    if (address(next) === shown.current) return
    shown.current = address(next)
    void visit('get', address(next), undefined, { only: ['hits', 'filter'], background: true })
  }
  useEffect(() => {
    const timer = setTimeout(() => search(asked), 200)
    return () => clearTimeout(timer)
  }, [asked])
  const change = (changes: Partial<Filter>) => setAsked({ ...asked, ...changes })
  const blank = Object.values({ ...asked, titles: '' }).every((value) => value.trim() === '')
  const people = [{ value: 'me', label: t('search.mine') }, ...editors.map(({ id, name }) => ({ value: id, label: name }))]
  const spaces = frame.spaces.map((space) => ({ value: space.key, label: named(space.emoji, space.name) }))
  return (
    <Frame title={t('nav.search')} frame={frame} at="search" act={act}>
      <AppHeader title={t('nav.search')} />
      <SearchField label={t('search.label')} placeholder={t('search.label')} autoFocus value={asked.q} onChange={(q) => change({ q })} onSubmit={(q) => search({ ...asked, q })} />
      <Row gap={2} wrap>
        <Select label={t('nav.space')} compact value={asked.space} onChange={(space) => change({ space })} options={[{ value: '', label: t('search.space.all') }, ...spaces]} />
        <Select label={t('labels')} compact value="" onChange={(label) => change({ label: added(asked.label, label) })} options={[{ value: '', label: t(asked.label === '' ? 'search.label.all' : 'search.label.more') }, ...left(asked.label, labels.map((value) => ({ value, label: value })))]} />
        <Select label={t('search.date')} compact value={asked.days} onChange={(days) => change({ days })} options={[{ value: '', label: t('search.date.all') }, ...DAYS.map((value) => ({ value, label: value === '1' ? t('search.today') : fill(t('search.lastDays'), { n: value }) }))]} />
        <Select label={t('search.editor')} compact value="" onChange={(author) => change({ author: added(asked.author, author) })} options={[{ value: '', label: t(asked.author === '' ? 'search.editor.all' : 'search.editor.more') }, ...left(asked.author, people)]} />
        <Select label={t('search.kind')} compact value={asked.kind} onChange={(kind) => change({ kind })} options={[{ value: '', label: t('search.kind.all') }, { value: 'page', label: t('search.kind.page') }, { value: 'post', label: t('search.kind.post') }]} />
        {parts(asked.label).map((label) => (
          <ToggleChip key={label} label={`#${label}`} pressed onChange={() => change({ label: without(asked.label, label) })} />
        ))}
        {parts(asked.author).map((id) => (
          <ToggleChip key={id} label={people.find((one) => one.value === id)?.label ?? '?'} pressed onChange={() => change({ author: without(asked.author, id) })} />
        ))}
        {place && asked.under !== '' ? <ToggleChip label={fill(t('search.under'), { title: place.title || t('untitled') })} pressed onChange={() => change({ under: '' })} /> : null}
        <ToggleChip label={t('search.titles')} pressed={asked.titles !== ''} onChange={(on) => change({ titles: on ? 'yes' : '' })} />
      </Row>
      {blank ? (
        <Empty icon="search" title={t('search.start')} body={t('search.start.body')} />
      ) : hits.length === 0 ? (
        <Empty icon="search" title={t('search.empty')} body={t('search.empty.body')} />
      ) : (
        <List label={t('nav.search')}>
          {hits.map((hit) => (
            <ListItem
              key={hit.id}
              title={named(hit.emoji, hit.title)}
              description={[hit.space, hit.file ?? '', hit.excerpt].filter(Boolean).join(' · ')}
              leading={hit.file === null ? undefined : [{ kind: 'icon', icon: 'paperclip', label: t('attach') }]}
              meta={hit.edited_at ? when(t, hit.edited_at) : undefined}
              trailing={hit.editor ? [{ kind: 'avatar', name: hit.editor }] : undefined}
              to={`/pages/${hit.id}`}
            />
          ))}
        </List>
      )}
    </Frame>
  )
}
