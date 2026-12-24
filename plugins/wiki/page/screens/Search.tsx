import { AppHeader, Button, Empty, List, ListItem, Row, SearchField, Select, Text, ToggleChip, useEffect, useRef, useState, useT, useVisit } from '@a-cloud/ui'
import { useAct, useAsk } from '../shared/act.ts'
import { fill, named, when, wordsOf } from '../shared/format.ts'
import { Frame, Loading } from '../shared/Frame.tsx'
import type { FrameData } from '../shared/types.ts'

type Filter = { q: string; space: string; label: string; author: string; days: string; titles: string; kind: string; under: string; from: string }
type Part = { hits: Hit[]; more: boolean }
type Hit = { id: number; title: string; emoji: string; space: string; file: string | null; comment: number | null; excerpt: string; editor: string | null; edited_at: string | null }
export type SearchData = { frame: FrameData; filter: Filter; place: { id: number; title: string } | null; hits: Hit[]; few: boolean; more: boolean; labels: string[]; editors: { id: string; name: string }[] }

const DAYS = ['1', '7', '30', '365']

type Option = { value: string; label: string }

const parts = (chosen: string): string[] => chosen.split(',').filter(Boolean)
const joined = (chosen: string, value: string): string => (value === '' ? '' : [...new Set([...parts(chosen), value])].join(','))
const without = (chosen: string, value: string): string => parts(chosen).filter((one) => one !== value).join(',')
const left = (chosen: string, options: Option[]): Option[] => options.filter((option) => !parts(chosen).includes(option.value))

const address = (filter: Filter, path = '/search'): string => {
  const set = Object.entries(filter).filter(([, value]) => value !== '')
  return `${path}?${set.map(([key, value]) => `${key}=${encodeURIComponent(value)}`).join('&')}`
}

export const withForms = (hits: Hit[], more: Hit[]): Hit[] => {
  const pages = hits.filter((hit) => hit.comment === null)
  const known = new Set(pages.map((hit) => hit.id))
  return [...pages, ...more.filter((hit) => !known.has(hit.id)), ...hits.filter((hit) => hit.comment !== null)]
}

const beside = (hit: Hit, t: ReturnType<typeof useT>) => {
  if (hit.comment !== null) return [{ kind: 'icon' as const, icon: 'comment' as const, label: t('comments') }]
  return hit.file === null ? undefined : [{ kind: 'icon' as const, icon: 'paperclip' as const, label: t('attach') }]
}

export function Search({ frame, filter, place, hits, few, more, labels, editors }: SearchData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const { ask, failed } = useAsk()
  const wanted = few ? address(filter, '/search/forms') : ''
  const [forms, setForms] = useState<{ of: string; hits: Hit[] }>({ of: '', hits: [] })
  const here = address(filter)
  const [further, setFurther] = useState<Part & { of: string }>({ of: '', hits: [], more: false })
  const added = further.of === here ? further : { of: here, hits: [], more }
  const [adding, setAdding] = useState(false)
  const [asked, setAsked] = useState(filter)
  const shown = useRef(address(filter))
  const search = (next: Filter) => {
    if (address(next) === shown.current) return
    shown.current = address(next)
    void visit('get', address(next), undefined, { only: ['hits', 'few', 'more', 'filter'], background: true })
  }
  useEffect(() => {
    const timer = setTimeout(() => search(asked), 200)
    return () => clearTimeout(timer)
  }, [asked])
  useEffect(() => {
    let open = true
    if (wanted !== '') void ask<Hit[]>(wanted, []).then((found) => open && setForms({ of: wanted, hits: found }))
    return () => {
      open = false
    }
  }, [wanted])
  const showMore = async () => {
    setAdding(true)
    const from = String(hits.length + added.hits.length)
    const next = await ask<Part | null>(address({ ...filter, from }, '/search/more'), null)
    setAdding(false)
    if (next) setFurther({ of: here, hits: [...added.hits, ...next.hits], more: next.more })
  }
  const waiting = wanted !== forms.of && wanted !== ''
  const all = waiting ? hits : withForms([...hits, ...added.hits], wanted === '' ? [] : forms.hits)
  const change = (changes: Partial<Filter>) => setAsked({ ...asked, ...changes })
  const words = wordsOf(filter.q)
  const blank = Object.values({ ...asked, titles: '' }).every((value) => value.trim() === '')
  const people = [{ value: 'me', label: t('search.mine') }, ...editors.map(({ id, name }) => ({ value: id, label: name }))]
  const spaces = frame.spaces.map((space) => ({ value: space.key, label: named(space.emoji, space.name) }))
  return (
    <Frame title={t('nav.search')} frame={frame} at="search" act={act}>
      <AppHeader title={t('nav.search')} />
      <SearchField label={t('search.label')} placeholder={t('search.label')} autoFocus value={asked.q} onChange={(q) => change({ q })} onSubmit={(q) => search({ ...asked, q })} />
      <Row gap={2} wrap>
        <Select label={t('nav.space')} compact value={asked.space} onChange={(space) => change({ space })} options={[{ value: '', label: t('search.space.all') }, ...spaces]} />
        <Select label={t('labels')} compact value="" onChange={(label) => change({ label: joined(asked.label, label) })} options={[{ value: '', label: t(asked.label === '' ? 'search.label.all' : 'search.label.more') }, ...left(asked.label, labels.map((value) => ({ value, label: value })))]} />
        <Select label={t('search.date')} compact value={asked.days} onChange={(days) => change({ days })} options={[{ value: '', label: t('search.date.all') }, ...DAYS.map((value) => ({ value, label: value === '1' ? t('search.today') : fill(t('search.lastDays'), { n: value }) }))]} />
        <Select label={t('search.editor')} compact value="" onChange={(author) => change({ author: joined(asked.author, author) })} options={[{ value: '', label: t(asked.author === '' ? 'search.editor.all' : 'search.editor.more') }, ...left(asked.author, people)]} />
        <Select label={t('search.kind')} compact value={asked.kind} onChange={(kind) => change({ kind })} options={[{ value: '', label: t('search.kind.all') }, { value: 'page', label: t('search.kind.page') }, { value: 'post', label: t('search.kind.post') }, { value: 'comment', label: t('search.kind.comment') }, { value: 'file', label: t('search.kind.file') }]} />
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
      ) : all.length === 0 && waiting ? (
        <Loading />
      ) : all.length === 0 ? (
        <Empty icon="search" title={t('search.empty')} body={t('search.empty.body')} />
      ) : (
        <List label={t('nav.search')}>
          {all.map((hit) => (
            <ListItem
              key={`${hit.id} ${hit.comment ?? ''} ${hit.file ?? ''}`}
              title={named(hit.emoji, hit.title)}
              description={[hit.space, hit.file ?? '', hit.excerpt].filter(Boolean).join(' · ')}
              marked={words}
              leading={beside(hit, t)}
              meta={hit.edited_at ? when(t, hit.edited_at) : undefined}
              oneLine
              trailing={hit.editor ? [{ kind: 'avatar', name: hit.editor, hideOnNarrow: true }] : undefined}
              to={`/pages/${hit.id}${hit.comment === null ? '' : '?comments=true'}`}
            />
          ))}
        </List>
      )}
      {added.more && all.length > 0 ? (
        <Row gap={2}>
          <Button disabled={adding} onPress={() => void showMore()}>
            {t('search.more')}
          </Button>
          {failed ? <Text tone="danger">{t('search.more.failed')}</Text> : null}
        </Row>
      ) : null}
    </Frame>
  )
}
