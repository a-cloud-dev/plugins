import { List, ListItem, useT, type IconName } from '@a-cloud/ui'
import { fill, when, type Texts } from '../shared/format.ts'
import type { Event } from '../shared/types.ts'

const ICONS: Record<Event['kind'], IconName> = { created: 'plus', changed: 'edit', removed: 'trash' }

export function eventText(t: Texts, event: Event): string {
  const what = t(`event.${event.action}`)
  return event.mine || event.who === null ? what : fill(t('event.by'), { what, who: event.who })
}

type Props = { events: Event[]; label: string; named?: boolean; books?: boolean; onRestore?: (event: Event) => void; onOpen?: (event: Event) => void }

export function EventList({ events, label, named = false, books = false, onRestore, onOpen }: Props) {
  const t = useT()
  return (
    <List label={label} empty={t('history.empty')}>
      {events.map((event) => (
        <ListItem
          key={event.id}
          title={named ? event.name || t('nameless') : eventText(t, event)}
          description={named ? [eventText(t, event), books ? event.book : ''].filter((part) => part !== '').join(' · ') : undefined}
          meta={when(t, event.at)}
          leading={[{ kind: 'icon', icon: ICONS[event.kind], label: eventText(t, event) }]}
          to={named && event.card !== null && event.kind !== 'removed' ? `/c/${event.card}` : undefined}
          onPress={onOpen && event.restorable ? () => onOpen(event) : undefined}
          actions={onRestore && event.restorable ? [{ id: 'restore', icon: 'clock', label: t(event.kind === 'removed' ? 'restore' : 'restore.version') }] : undefined}
          onAction={() => onRestore?.(event)}
        />
      ))}
    </List>
  )
}
