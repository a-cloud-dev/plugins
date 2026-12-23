import { Button, Callout, Empty, Row, SearchField, Stack, Text, ToggleChip, useState, useT } from '@a-cloud/ui'
import type { Search as Data } from '../generated.ts'
import { problemKey, useAct } from '../shared/act.ts'
import { offsetNow } from '../shared/clock.ts'
import { Frame } from '../shared/Frame.tsx'
import { Hits } from '../shared/Hits.tsx'

const PARTS = ['from:', 'from:me', 'in:', 'has:file', 'has:link', 'has:pin', 'is:saved', 'is:thread', 'after:', 'before:', 'on:'] as const

const addressOf = (query: string, after?: string): string => `/search?query=${encodeURIComponent(query)}&offset=${offsetNow()}${after === undefined ? '' : `&after=${encodeURIComponent(after)}`}`

export const wordsIn = (query: string): string[] =>
  query
    .replaceAll('"', ' ')
    .split(/\s+/)
    .filter((word) => word !== '' && !/^[a-z]+:/i.test(word))
    .map((word) => word.slice(0, 100))
    .slice(0, 20)

export function Search({ frame, query, hits, next, problem }: Data) {
  const t = useT()
  const act = useAct()
  const [typed, setTyped] = useState(query)
  const find = (text: string) => act.go(addressOf(text.trim()))
  const toggle = (part: string) => {
    if (part.endsWith(':')) return setTyped(`${typed.trimEnd()} ${part}`.trimStart())
    const words = typed.split(/\s+/).filter(Boolean)
    const changed = (words.includes(part) ? words.filter((word) => word !== part) : [...words, part]).join(' ')
    setTyped(changed)
    if (query !== '') find(changed)
  }
  return (
    <Frame title={t('nav.search')} frame={frame} at="chat" act={act}>
      <Stack gap={2}>
        <SearchField label={t('search.label')} placeholder={t('search.example')} value={typed} onChange={setTyped} onSubmit={find} autoFocus wide />
        <Row gap={1} wrap>
          {PARTS.map((part) => <ToggleChip key={part} label={part} pressed={typed.split(/\s+/).includes(part)} onChange={() => toggle(part)} />)}
        </Row>
        {query === '' ? <Text tone="muted" size="small">{t('search.about')}</Text> : null}
      </Stack>
      {problem ? <Callout tone="info">{t(problemKey(problem))}</Callout> : null}
      {query !== '' && !problem && hits.length === 0 ? <Empty icon="search" title={t('search.none')} body={next ? t('search.further') : t('search.try')} /> : null}
      {hits.length > 0 ? <Hits hits={hits} marked={wordsIn(query)} label={t('nav.search')} /> : null}
      {next ? <Button onPress={() => act.go(addressOf(query, next))}>{t('search.more')}</Button> : null}
    </Frame>
  )
}
