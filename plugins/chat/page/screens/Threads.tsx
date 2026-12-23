import { Empty, List, ListItem, useT } from '@a-cloud/ui'
import { post, type Threads as Data } from '../generated.ts'
import { useAct } from '../shared/act.ts'
import { whenOf } from '../shared/clock.ts'
import { Frame } from '../shared/Frame.tsx'
import { plainOf } from '../shared/plain.ts'
import { pathOf } from '../shared/rooms.ts'

export function Threads({ frame, threads }: Data) {
  const t = useT()
  const act = useAct()
  return (
    <Frame title={t('nav.threads')} frame={frame} at="threads" act={act}>
      {threads.length === 0 ? (
        <Empty icon="comment" title={t('threads.empty')} body={t('threads.about')} />
      ) : (
        <List label={t('nav.threads')}>
          {threads.map(({ message, room_name, direct, fresh }) => (
            <ListItem
              key={message.id}
              title={plainOf(message.text).slice(0, 400) || (message.file?.name ?? t('message.deleted'))}
              description={`${message.name} · ${direct ? '' : '#'}${room_name || t('room.nameless')} · ${t(message.replies === 1 ? 'thread.one' : 'thread.many').replace('{count}', String(message.replies))}`}
              meta={whenOf(message.at, t('locale'))}
              leading={[{ kind: 'avatar', name: message.name }]}
              trailing={fresh > 0 ? [{ kind: 'tag', label: t('thread.fresh').replace('{count}', String(fresh)), signal: 'red', strong: true }] : undefined}
              to={pathOf(message.room, { at: message.id, thread: message.id })}
              actions={[{ id: 'unfollow', icon: 'bell', label: t('thread.unfollow') }]}
              onAction={() => void act.run(post(`/c/${message.room}/follow`), { event: message.id, on: false }, t('thread.unfollowed'))}
            />
          ))}
        </List>
      )}
    </Frame>
  )
}
