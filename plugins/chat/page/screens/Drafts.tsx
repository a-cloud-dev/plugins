import { Empty, List, ListItem, useT } from '@a-cloud/ui'
import { post, type Drafts as Data } from '../generated.ts'
import { useAct } from '../shared/act.ts'
import { whenOf } from '../shared/clock.ts'
import { Frame } from '../shared/Frame.tsx'
import { plainOf } from '../shared/plain.ts'
import { pathOf } from '../shared/rooms.ts'

export function Drafts({ frame, drafts }: Data) {
  const t = useT()
  const act = useAct()
  return (
    <Frame title={t('nav.drafts')} frame={frame} at="drafts" act={act}>
      {drafts.length === 0 ? (
        <Empty icon="edit" title={t('drafts.empty')} body={t('drafts.about')} />
      ) : (
        <List label={t('nav.drafts')}>
          {drafts.map((draft) => (
            <ListItem
              key={draft.id}
              title={plainOf(draft.words)}
              description={`${draft.direct ? '' : '#'}${draft.room_name || t('room.nameless')}${draft.thread === '' ? '' : ` · ${t('thread.title')}`}`}
              meta={whenOf(draft.changed_at, t('locale'))}
              to={pathOf(draft.room, { thread: draft.thread })}
              actions={[{ id: 'drop', icon: 'trash', label: t('drafts.drop'), danger: true }]}
              onAction={() => void act.run(post(`/c/${draft.room}/draft`), { thread: draft.thread === '' ? null : draft.thread, text: '' }).then((ok) => (ok ? act.go('/drafts') : undefined))}
            />
          ))}
        </List>
      )}
    </Frame>
  )
}
