import { AppHeader, Button, Callout, Page, reasonOf, Row, Stack, Text, TitleField, useCall, useFormat, useLocale, useRemember, useState, useT, useVisit } from '@a-cloud/ui'
import { Closing, Cover, Filling, Logo } from '../ask/Filling.tsx'
import type { Values } from '../ask/value.ts'
import { MarksList, type Marks } from '../ask/MarksList.tsx'
import { prefilled } from '../ask/prefill.ts'
import { get, post } from '../generated.ts'
import type { Dress, Head, Item } from '../shared/types.ts'

export type FillData = {
  id: number
  head: Head
  brand: Dress | null
  items: Item[]
  full: string[]
  door: 'open' | 'early' | 'closed' | 'full' | 'nobody'
  from: string | null
  closed: string
  names: boolean
  once: boolean
  progress: boolean
  answered: boolean
  own: { code: string; changes: boolean } | null
  start: Values
  given: Record<string, string>
  code: string | null
}

type Draft = { values: Values; at: number }

type Arrived = { thanks: string; code: string | null; marks: Marks | null }

const isArrived = (said: unknown): said is Arrived => typeof said === 'object' && said !== null && 'thanks' in said

const NOTHING: Draft = { values: {}, at: 0 }

function Note({ head, brand, title, words, again, code = null, marks = null }: { head: Head; brand: Dress | null; title: string; words: string; again?: (() => void) | undefined; code?: string | null; marks?: Marks | null }) {
  const t = useT()
  return (
    <Stack gap={4}>
      <Cover head={head} brand={brand} />
      <Logo head={head} brand={brand} />
      <TitleField label={t('form.title')} value={title} readOnly />
      {words === '' ? null : <Text>{words}</Text>}
      {marks === null ? null : <MarksList marks={marks} />}
      {again || code !== null ? (
        <Row gap={2} wrap>
          {code === null ? null : <Button variant="outlined" to={`/a/${code}`}>{t('fill.own')}</Button>}
          {again ? <Button variant="outlined" onPress={again}>{t('fill.again')}</Button> : null}
        </Row>
      ) : null}
      <Closing brand={brand} />
    </Stack>
  )
}

function Told({ names, once, hasFiles }: { names: boolean; once: boolean; hasFiles: boolean }) {
  const t = useT()
  if (names) return <Callout>{t('fill.names')}</Callout>
  return (
    <Callout title={t('fill.nameless')}>
      <Stack gap={2}>
        {once ? <Text>{t('fill.nameless.once')}</Text> : null}
        <Text>{t('fill.nameless.told')}</Text>
        {hasFiles ? <Text>{t('fill.nameless.files')}</Text> : null}
      </Stack>
    </Callout>
  )
}

const filesOf = (values: Values): string[] => Object.values(values).flatMap(({ files = [] }) => files.map(({ id }) => id))

function useDoor({ door, from, closed, answered, head }: FillData): { title: string; words: string } | null {
  const t = useT()
  const { fill, when } = useFormat()
  const name = head.title || t('form.untitled')
  if (answered) return { title: name, words: t('fill.answered') }
  if (door === 'open') return null
  if (door === 'early') return { title: name, words: from === null ? t('fill.closed') : fill('fill.early', { when: when(from, 'datetime') }) }
  if (door === 'nobody') return { title: name, words: t('fill.nobody') }
  return { title: name, words: closed || t(door === 'full' ? 'fill.full' : 'fill.closed') }
}

export function Fill(data: FillData) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const locale = useLocale()
  const { id, head, brand, items, full, names, once, progress, code, own, start, given } = data
  const [draft, setDraft] = useRemember<Draft>(code === null ? NOTHING : { values: start, at: 0 }, code === null ? `fill-${id}` : `change-${code}`)
  const [wrong, setWrong] = useState<Record<string, string>>({})
  const [returned, setReturned] = useState(0)
  const [isBusy, setBusy] = useState(false)
  const [arrived, setArrived] = useState<Arrived | null>(null)
  const values = code === null ? { ...prefilled(items, given), ...draft.values } : draft.values
  const kept = new Set(filesOf(start))
  const door = useDoor(data)
  const title = head.title || t('form.untitled')
  const send = async (all: Values) => {
    setBusy(true)
    const { data: said, errors } = await call('post', post(`/f/${id}`), { values: all, names, code }, { files: filesOf(all).filter((file) => !kept.has(file)) })
    setWrong(errors)
    if (!isArrived(said)) {
      if (!('call' in errors)) await visit('get', get(`/f/${id}`), code === null ? given : { ...given, change: code })
      setReturned((count) => count + 1)
      return setBusy(false)
    }
    setBusy(false)
    setArrived(said)
    setDraft(NOTHING)
  }
  const change = (next: Values) => {
    setWrong((held) => Object.fromEntries(Object.entries(held).filter(([item]) => next[item] === values[item])))
    setDraft({ ...draft, values: next })
  }
  const told = <Told names={names} once={once} hasFiles={items.some(({ kind }) => kind === 'file')} />
  const isSaid = items.some((item) => wrong[item.id] !== undefined)
  const general = Object.keys(wrong).length === 0 || isSaid ? '' : reasonOf(wrong, locale, t) || t('fill.changed')
  const body = () => {
    if (arrived !== null) return <Note head={head} brand={brand} title={t('fill.thanks')} words={arrived.thanks || t('fill.sent')} code={arrived.code} marks={arrived.marks} again={once || code !== null ? undefined : () => setArrived(null)} />
    if (door !== null) return <Note head={head} brand={brand} {...door} code={own?.code} />
    return (
      <Stack gap={4}>
        <Filling head={head} brand={brand} items={items} values={values} at={draft.at} mixing={id} full={full} wrong={wrong} returned={returned} progress={progress} busy={isBusy} sendWords={t(code === null ? 'fill.send' : 'fill.save')} told={told} onValues={change} onAt={(at) => setDraft({ ...draft, at })} onSend={(all) => void send(all)} />
        {general === '' ? null : <Callout tone="danger" title={t('fill.not.sent')}>{general}</Callout>}
      </Stack>
    )
  }
  return (
    <Page title={title} width="readable" heading="content" nav="none">
      <AppHeader title={title} />
      {body()}
    </Page>
  )
}
