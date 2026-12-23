import { Button, Callout, Empty, List, ListItem, Row, SearchField, Section, Select, Stack, ToggleChip, useState, useT } from '@a-cloud/ui'
import { post, type Search as Data } from '../generated.ts'
import { problemKey, useAct, type Outcome } from '../shared/act.ts'
import { offsetNow } from '../shared/clock.ts'
import { Frame } from '../shared/Frame.tsx'
import { Hits } from '../shared/Hits.tsx'
import { FLAGS, readQuery, wordsIn, writeQuery, type Asked } from '../shared/query.ts'
import { isChannel, matching, pathOf, titleOf } from '../shared/rooms.ts'
import { statusText } from '../shared/status.ts'

const MOST_CHATS = 5
const MOST_OFFERED = 300
const TIMES = ['', 'today', 'week', 'month'] as const

const addressOf = (query: string, after?: string): string => `/search?query=${encodeURIComponent(query)}&offset=${offsetNow()}${after === undefined ? '' : `&after=${encodeURIComponent(after)}`}`

const named = (names: string[], chosen: string) => [...new Set([chosen, ...names])].filter((name) => name.trim() !== '').slice(0, MOST_OFFERED).map((name) => ({ value: name, label: name }))

function Filters({ asked, frame, onChange }: { asked: Asked; frame: Data['frame']; onChange: (more: Partial<Asked>) => void }) {
  const t = useT()
  const people = frame.rooms.filter((room) => room.kind === 'direct').map((room) => room.name)
  const places = frame.rooms.filter((room) => room.kind !== 'direct').map((room) => room.name)
  const isMe = asked.from === 'me'
  return (
    <Row gap={2} wrap>
      <Select compact label={t('search.from')} value={asked.from} options={[{ value: '', label: t('search.anyone') }, { value: 'me', label: t('search.me') }, ...named(people, isMe ? '' : asked.from)]} onChange={(from) => onChange({ from })} />
      <Select compact label={t('search.in')} value={asked.inside} options={[{ value: '', label: t('search.anywhere') }, ...named(places, asked.inside)]} onChange={(inside) => onChange({ inside })} />
      <Select compact label={t('search.since')} value={asked.since} options={TIMES.map((value) => ({ value, label: t(`search.since.${value || 'any'}`) }))} onChange={(value) => onChange({ since: TIMES.find((one) => one === value) ?? '' })} />
      {FLAGS.map((flag) => <ToggleChip key={flag} label={t(`search.${flag}`)} pressed={asked.flags.includes(flag)} onChange={() => onChange({ flags: asked.flags.includes(flag) ? asked.flags.filter((one) => one !== flag) : [...asked.flags, flag] })} />)}
    </Row>
  )
}

export function Search({ frame, query, people, hits, next, problem }: Data) {
  const t = useT()
  const act = useAct()
  const [asked, setAsked] = useState(() => readQuery(query))
  const find = (wanted: Asked) => act.go(addressOf(writeQuery(wanted)))
  const change = (more: Partial<Asked>) => {
    const wanted = { ...asked, ...more }
    setAsked(wanted)
    if (writeQuery(wanted) !== '') find(wanted)
  }
  const { words } = readQuery(query)
  const isPlain = words !== '' && words === query.trim()
  const chats = isPlain ? matching(frame.rooms.filter((room) => !(room.kind === 'direct' && people.some((person) => person.name === room.name))), words).slice(0, MOST_CHATS) : []
  const talk = async (person: string) => {
    const { ok, value, reason } = await act.ask<Outcome>(post('/talk'), { people: [person], key: `search-${person}` })
    if (!ok) act.say(reason)
    else if (value?.go) act.go(value.go)
  }
  const isFound = hits.length + people.length + chats.length > 0
  return (
    <Frame title={t('nav.search')} frame={frame} at="chat" act={act} listed>
      <Stack gap={2}>
        <SearchField label={t('search.label')} placeholder={t('search.example')} value={asked.words} onChange={(typed) => setAsked({ ...asked, words: typed })} onSubmit={(typed) => find({ ...asked, words: typed })} autoFocus wide />
        <Filters asked={asked} frame={frame} onChange={change} />
      </Stack>
      {problem ? <Callout tone="info">{t(problemKey(problem))}</Callout> : null}
      {people.length === 0 ? null : (
        <Section title={t('search.people')}>
          <List label={t('search.people')}>
            {people.map((person) => <ListItem key={person.id} title={person.name} description={statusText(person.status) || undefined} marked={wordsIn(query)} leading={[{ kind: 'avatar', name: person.name }]} onPress={() => void talk(person.id)} />)}
          </List>
        </Section>
      )}
      {chats.length === 0 ? null : (
        <Section title={t('search.chats')}>
          <List label={t('search.chats')}>
            {chats.map((room) => <ListItem key={room.id} title={titleOf(room, t('room.nameless'))} description={room.topic || undefined} marked={wordsIn(query)} leading={[{ kind: 'icon', icon: isChannel(room) ? 'comment' : 'people', label: t(isChannel(room) ? 'search.channel' : 'search.chat') }]} to={pathOf(room.id)} />)}
          </List>
        </Section>
      )}
      {query !== '' && !problem && !isFound ? <Empty icon="search" title={t('search.none')} body={next ? t('search.further') : t('search.try')} /> : null}
      {hits.length > 0 ? <Section title={t('search.messages')}><Hits hits={hits} marked={wordsIn(query)} label={t('search.messages')} /></Section> : null}
      {next ? <Row><Button onPress={() => act.go(addressOf(query, next))}>{t('search.more')}</Button></Row> : null}
    </Frame>
  )
}
