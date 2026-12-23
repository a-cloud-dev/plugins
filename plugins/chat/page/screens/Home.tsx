import { Button, Empty, List, ListItem, Text, useState, useT, type Mark } from '@a-cloud/ui'
import { NewChannel } from '../dialogs/NewChannel.tsx'
import type { Home as Data, RoomLine } from '../generated.ts'
import { useAct } from '../shared/act.ts'
import { whenOf } from '../shared/clock.ts'
import { Frame } from '../shared/Frame.tsx'
import { plainOf } from '../shared/plain.ts'
import { newest, pathOf, titleOf } from '../shared/rooms.ts'

const MOST = 100

function marksOf(room: RoomLine, t: (key: string) => string): Mark[] {
  if (room.invited) return [{ kind: 'tag', label: t('nav.invited'), signal: 'green', strong: true }]
  return [
    ...(room.draft ? [{ kind: 'icon' as const, icon: 'edit' as const, label: t('nav.drafts') }] : []),
    ...(room.unread > 0 ? [{ kind: 'tag' as const, label: String(room.unread), signal: room.mentions > 0 ? ('red' as const) : ('blue' as const), strong: true }] : []),
  ]
}

export function Home({ frame }: Data) {
  const t = useT()
  const act = useAct()
  const [creating, setCreating] = useState(false)
  const rooms = newest(frame)
  return (
    <Frame title={t('nav.home')} frame={frame} at="home" act={act}>
      {rooms.length === 0 ? (
        <Empty icon="inbox" title={t('home.empty')} body={t('home.start')}>
          <Button variant="filled" onPress={() => act.go('/people')}>{t('message.new')}</Button>
          <Button onPress={() => setCreating(true)}>{t('channel.new')}</Button>
        </Empty>
      ) : (
        <List label={t('nav.home')}>
          {rooms.slice(0, MOST).map((room) => (
            <ListItem
              key={room.id}
              title={titleOf(room, t('room.nameless'))}
              description={room.said === '' ? room.topic || t('feed.empty') : `${room.by}: ${plainOf(room.said)}`}
              meta={room.at === null ? undefined : whenOf(room.at, t('locale'))}
              leading={[room.kind === 'direct' ? { kind: 'avatar', name: room.name } : { kind: 'icon', icon: room.kind === 'group' ? 'people' : 'comment', label: t(`kind.${room.kind}`), framed: true }]}
              trailing={marksOf(room, t)}
              to={pathOf(room.id)}
            />
          ))}
        </List>
      )}
      {frame.more_rooms || rooms.length > MOST ? <Text tone="muted" size="small">{t('home.more')}</Text> : null}
      {creating ? <NewChannel act={act} onClose={() => setCreating(false)} /> : null}
    </Frame>
  )
}
