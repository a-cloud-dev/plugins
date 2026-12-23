import { Button, Empty, List, ListItem, Row, SearchField, Section, useState, useT } from '@a-cloud/ui'
import { NewChannel } from '../dialogs/NewChannel.tsx'
import { post, type Channels as Data } from '../generated.ts'
import { useAct } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import { isChannel, matching, pathOf, titleOf } from '../shared/rooms.ts'

export function Channels({ frame, listed }: Data) {
  const t = useT()
  const act = useAct()
  const [typed, setTyped] = useState('')
  const [creating, setCreating] = useState(false)
  const wanted = typed.trim().toLowerCase()
  const open = listed.filter((channel) => `${channel.name} ${channel.topic}`.toLowerCase().includes(wanted))
  const own = matching(frame.rooms.filter(isChannel), typed.trim())
  const teamOf = (id: number | null) => frame.teams.find((team) => team.id === id)?.name ?? ''
  return (
    <Frame title={t('nav.browse')} frame={frame} at="teams" act={act}>
      <Row gap={2}>
        <SearchField label={t('channels.find')} placeholder={t('channels.find')} value={typed} onChange={setTyped} autoFocus />
        <Button variant="filled" onPress={() => setCreating(true)}>{t('channel.new')}</Button>
      </Row>
      <Section title={t('channels.open')} hint={t('channels.openHint')}>
        <List label={t('channels.open')} empty={t('channels.noneOpen')}>
          {open.map((channel) => (
            <ListItem
              key={channel.room}
              title={channel.name}
              description={[teamOf(channel.team), channel.topic].filter(Boolean).join(' · ') || undefined}
              trailing={channel.wished ? [{ kind: 'tag', label: t('channels.asked') }] : undefined}
              actions={channel.wished ? undefined : [{ id: 'ask', icon: 'plus', label: t('channels.ask') }]}
              onAction={() => void act.run(post(`/c/${channel.room}/wish`), {}, t('channels.asked')).then((ok) => (ok ? act.go('/channels') : undefined))}
            />
          ))}
        </List>
      </Section>
      <Section title={t('channels.yours')}>
        {own.length === 0 ? <Empty title={t('channels.none')} icon="comment" /> : (
          <List label={t('channels.yours')}>
            {own.map((room) => <ListItem key={room.id} title={titleOf(room, t('room.nameless'))} description={room.topic || undefined} to={pathOf(room.id)} />)}
          </List>
        )}
      </Section>
      {creating ? <NewChannel teams={frame.teams} act={act} onClose={() => setCreating(false)} /> : null}
    </Frame>
  )
}
