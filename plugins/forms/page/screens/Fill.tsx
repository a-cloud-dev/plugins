import { AppHeader, Button, Callout, Page, Row, Stack, Text, TitleField, useCall, useFormat, useRemember, useState, useT } from '@a-cloud/ui'
import { Closing, Cover, Filling, Logo } from '../ask/Filling.tsx'
import type { Values } from '../ask/value.ts'
import { post } from '../generated.ts'
import type { Dress, Head, Item } from '../shared/types.ts'

export type FillData = {
  id: number
  head: Head
  brand: Dress | null
  items: Item[]
  left: Record<string, number>
  door: 'open' | 'early' | 'closed' | 'full'
  from: string | null
  closed: string
  names: boolean
  once: boolean
  progress: boolean
  answered: boolean
}

type Draft = { values: Values; at: number }

const NOTHING: Draft = { values: {}, at: 0 }

function Note({ head, brand, title, words, again }: { head: Head; brand: Dress | null; title: string; words: string; again?: (() => void) | undefined }) {
  const t = useT()
  return (
    <Stack gap={4}>
      <Cover head={head} brand={brand} />
      <Logo head={head} brand={brand} />
      <TitleField label={t('form.title')} value={title} readOnly />
      {words === '' ? null : <Text>{words}</Text>}
      {again ? <Row><Button variant="outlined" onPress={again}>{t('fill.again')}</Button></Row> : null}
      <Closing brand={brand} />
    </Stack>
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
  return { title: name, words: closed || t(door === 'full' ? 'fill.full' : 'fill.closed') }
}

export function Fill(data: FillData) {
  const t = useT()
  const call = useCall()
  const { id, head, brand, items, left, names, once, progress } = data
  const [draft, setDraft] = useRemember<Draft>(NOTHING, `fill-${id}`)
  const [wrong, setWrong] = useState<Record<string, string>>({})
  const [isBusy, setBusy] = useState(false)
  const [thanks, setThanks] = useState<string | null>(null)
  const door = useDoor(data)
  const title = head.title || t('form.untitled')
  const send = async (values: Values) => {
    setBusy(true)
    const { data: said, errors } = await call('post', post(`/f/${id}`), { values, names }, { files: filesOf(values) })
    setBusy(false)
    setWrong(errors)
    if (typeof said !== 'string') return
    setThanks(said)
    setDraft(NOTHING)
  }
  const told = <Callout>{t(names ? 'fill.names' : once ? 'fill.nameless.once' : 'fill.nameless')}</Callout>
  const general = wrong[''] ?? ''
  const body = () => {
    if (thanks !== null) return <Note head={head} brand={brand} title={t('fill.thanks')} words={thanks || t('fill.sent')} again={once ? undefined : () => setThanks(null)} />
    if (door !== null) return <Note head={head} brand={brand} {...door} />
    return (
      <Stack gap={4}>
        <Filling head={head} brand={brand} items={items} values={draft.values} at={draft.at} mixing={id} left={left} wrong={wrong} progress={progress} busy={isBusy} sendWords={t('fill.send')} told={told} onValues={(values) => setDraft({ ...draft, values })} onAt={(at) => setDraft({ ...draft, at })} onSend={(values) => void send(values)} />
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
