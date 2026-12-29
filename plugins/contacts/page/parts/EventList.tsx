import { List, ListItem, useFormat, useT, type Format, type IconName } from '@a-cloud/ui'
import { pageOf, short, turned, type Texts } from '../shared/format.ts'
import type { Deed, Deeds, Event } from '../shared/types.ts'

const ICONS: Record<Event['kind'], IconName> = { created: 'plus', changed: 'edit', removed: 'trash' }

export function didText(t: Texts, { fill, many }: Format, deed: { action: string; count: number; name: string; kind?: string }): string {
  const what = deed.count === 1 ? short(deed.name, 200) || t('nameless') : many('people.many', deed.count)
  return fill(deed.action === '' ? t(`elsewhere.${deed.kind}`) : t(`did.${deed.action}`), { what })
}

export function EventList({ events, label, onRestore }: { events: Event[]; label: string; onRestore: (event: Event) => void }) {
  const t = useT()
  const { when } = useFormat()
  const text = (event: Event): string => (event.action === '' ? t(`event.${event.kind}`) : t(`event.${event.action}`))
  return (
    <List label={label} empty={t('history.empty')}>
      {events.map((event) => (
        <ListItem
          key={event.id}
          title={text(event)}
          description={event.mine ? undefined : (event.who ?? t('elsewhere'))}
          meta={when(event.at)}
          leading={[{ kind: 'icon', icon: ICONS[event.kind], label: text(event) }]}
          actions={event.restorable ? [{ id: 'restore', icon: 'clock', label: t(event.kind === 'removed' ? 'restore' : 'restore.version'), text: t('restore') }] : undefined}
          onAction={() => onRestore(event)}
        />
      ))}
    </List>
  )
}

const canUndo = (deed: Deed): boolean => deed.mine && deed.writable && !deed.undone && deed.step !== '' && deed.action !== 'undone'

type Props = { deeds: Deeds; books: boolean; onUndo: (deed: Deed) => void; onPage: (page: number) => void }

export function DeedList({ deeds, books, onUndo, onPage }: Props) {
  const t = useT()
  const format = useFormat()
  const about = (deed: Deed): string => [deed.mine ? '' : (deed.who ?? t('elsewhere')), books ? deed.book : '', deed.undone ? t('undo.done') : ''].filter((part) => part !== '').join(' · ')
  return (
    <List label={t('nav.history')} empty={t('history.empty')} page={pageOf(deeds, 50)} onPage={(way) => onPage(turned(deeds.page, way))}>
      {deeds.rows.map((deed) => (
        <ListItem
          key={deed.id}
          title={didText(t, format, deed)}
          description={about(deed) || undefined}
          meta={format.when(deed.at)}
          leading={[{ kind: 'icon', icon: ICONS[deed.kind], label: t(`event.${deed.kind}`) }]}
          to={deed.card === null ? undefined : `/c/${deed.card}`}
          actions={canUndo(deed) ? [{ id: 'undo', icon: 'clock', label: t('undo'), text: t('undo') }] : undefined}
          onAction={() => onUndo(deed)}
        />
      ))}
    </List>
  )
}
