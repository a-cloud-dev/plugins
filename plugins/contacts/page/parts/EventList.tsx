import { List, ListItem, useT, type IconName } from '@a-cloud/ui'
import { count, fill, short, when, type Texts } from '../shared/format.ts'
import type { Deed, Event } from '../shared/types.ts'

const ICONS: Record<Event['kind'], IconName> = { created: 'plus', changed: 'edit', removed: 'trash' }

export function didText(t: Texts, deed: { action: string; count: number; name: string; kind?: string }): string {
  const what = deed.count === 1 ? short(deed.name, 200) || t('nameless') : fill(t('people.many'), { n: count(t, deed.count) })
  return fill(deed.action === '' ? t(`elsewhere.${deed.kind}`) : t(`did.${deed.action}`), { what })
}

export function EventList({ events, label, onRestore }: { events: Event[]; label: string; onRestore: (event: Event) => void }) {
  const t = useT()
  const text = (event: Event): string => (event.action === '' ? t(`event.${event.kind}`) : t(`event.${event.action}`))
  return (
    <List label={label} empty={t('history.empty')}>
      {events.map((event) => (
        <ListItem
          key={event.id}
          title={text(event)}
          description={event.mine ? undefined : (event.who ?? t('elsewhere'))}
          meta={when(t, event.at)}
          leading={[{ kind: 'icon', icon: ICONS[event.kind], label: text(event) }]}
          actions={event.restorable ? [{ id: 'restore', icon: 'clock', label: t(event.kind === 'removed' ? 'restore' : 'restore.version') }] : undefined}
          onAction={() => onRestore(event)}
        />
      ))}
    </List>
  )
}

const canUndo = (deed: Deed): boolean => deed.mine && deed.writable && !deed.undone && deed.step !== '' && deed.action !== 'undone'

type Props = { deeds: Deed[]; books: boolean; onUndo: (deed: Deed) => void }

export function DeedList({ deeds, books, onUndo }: Props) {
  const t = useT()
  const about = (deed: Deed): string => [deed.mine ? '' : (deed.who ?? t('elsewhere')), books ? deed.book : '', deed.undone ? t('undo.done') : ''].filter((part) => part !== '').join(' · ')
  return (
    <List label={t('nav.history')} empty={t('history.empty')}>
      {deeds.map((deed) => (
        <ListItem
          key={deed.id}
          title={didText(t, deed)}
          description={about(deed) || undefined}
          meta={when(t, deed.at)}
          leading={[{ kind: 'icon', icon: ICONS[deed.kind], label: t(`event.${deed.kind}`) }]}
          to={deed.card === null ? undefined : `/c/${deed.card}`}
          actions={canUndo(deed) ? [{ id: 'undo', icon: 'clock', label: t('undo') }] : undefined}
          onAction={() => onUndo(deed)}
        />
      ))}
    </List>
  )
}
