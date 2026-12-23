import { List, ListItem, type Mark, useT } from '@a-cloud/ui'
import type { Hit } from '../generated.ts'
import { whenOf } from './clock.ts'
import { plainOf } from './plain.ts'
import { pathOf } from './rooms.ts'

const wordsOf = (hit: Hit): string => plainOf(hit.message.text) || (hit.message.file?.name ?? '')

export function Hits({ hits, label, empty, withRoom = true, marked = [] }: { hits: Hit[]; marked?: string[]; label: string; empty?: string; withRoom?: boolean }) {
  const t = useT()
  return (
    <List label={label} empty={empty}>
      {hits.map((hit) => {
        const { message } = hit
        const place = withRoom ? ` · ${hit.room_name || t('room.nameless')}` : ''
        const marks: Mark[] = [
          ...(message.thread ? [{ kind: 'icon' as const, icon: 'comment' as const, label: t('thread.title') }] : []),
          ...(message.file ? [{ kind: 'icon' as const, icon: 'paperclip' as const, label: message.file.name }] : []),
          ...(message.saved ? [{ kind: 'icon' as const, icon: 'bookmark' as const, label: t('save.is') }] : []),
        ]
        return (
          <ListItem
            key={message.id}
            title={wordsOf(hit).slice(0, 400) || t('message.deleted')}
            description={`${message.name}${place}`}
            marked={marked}
            meta={whenOf(message.at, t('locale'))}
            leading={[{ kind: 'avatar', name: message.name }]}
            trailing={marks}
            to={pathOf(message.room, { at: message.thread ?? message.id, thread: message.thread })}
          />
        )
      })}
    </List>
  )
}
