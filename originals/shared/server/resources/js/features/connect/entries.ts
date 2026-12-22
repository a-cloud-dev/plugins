import type { AccessContextView } from '@/types/api'
import type { Translator } from '@/i18n'
import type { MenuEntry } from '@/ui/Menu'
import { accessStateFor } from '@/ui/useAccess'
import { absoluteUrl } from '@/ui/hooks/absoluteUrl'
import { BookOpenIcon, CalendarPlusIcon, LockIcon, MailIcon, MessageSquareIcon, PhoneIcon, SquareCheckBigIcon, UserPlusIcon, VideoIcon } from 'lucide-react'
import { startIn, type FileRef, type Intents, type PersonRef } from './intents'

export type Suite = { calls: boolean; disabled: readonly string[]; access?: AccessContextView }

type Offer = { app: string; needsCalls?: boolean; entry: MenuEntry }

function allowed(suite: Suite, t: Translator, offers: readonly (Offer | null)[]): MenuEntry[] {
  return offers.flatMap((offer) => {
    if (!offer || suite.disabled.includes(offer.app) || (offer.needsCalls && !suite.calls)) return []
    const zone = accessStateFor(suite.access, offer.app)
    if (zone.hidden) return []
    if (zone.locked && !('kind' in offer.entry)) {
      const label = `${offer.entry.label} (${t('zone.onlyVia', { zone: zone.zoneLabel ?? zone.requiredZone ?? 'VPN' })})`
      return [{ ...offer.entry, label, icon: LockIcon, disabled: true }]
    }
    return [offer.entry]
  })
}

function fullLink(link?: string): string | undefined {
  if (!link) return undefined
  return link.startsWith('/') ? absoluteUrl(link) : link
}

export function personEntries(person: PersonRef, t: Translator, suite: Suite, known = true): MenuEntry[] {
  const reachable = Boolean(person.username)
  return allowed(suite, t, [
    reachable ? { app: 'chat', entry: { id: 'connect-chat', label: t('connect.chat'), icon: MessageSquareIcon, onSelect: () => startIn('chat', { people: [person] }) } } : null,
    reachable ? { app: 'chat', needsCalls: true, entry: { id: 'connect-video', label: t('connect.video'), icon: VideoIcon, onSelect: () => startIn('chat', { people: [person], call: 'video' }) } } : null,
    reachable ? { app: 'chat', needsCalls: true, entry: { id: 'connect-audio', label: t('connect.audio'), icon: PhoneIcon, onSelect: () => startIn('chat', { people: [person], call: 'audio' }) } } : null,
    person.email ? { app: 'mail', entry: { id: 'connect-mail', label: t('connect.mail'), icon: MailIcon, onSelect: () => startIn('mail', { to: [person] }) } } : null,
    { app: 'calendar', entry: { id: 'connect-event', label: t('connect.meet'), icon: CalendarPlusIcon, onSelect: () => startIn('calendar', { guests: [person] }) } },
    known || !person.email ? null : { app: 'contacts', entry: { id: 'connect-contact', label: t('connect.contact'), icon: UserPlusIcon, onSelect: () => startIn('contacts', { name: person.name, email: person.email ?? undefined }) } },
  ])
}

export function fileEntries(file: FileRef, t: Translator, suite: Suite): MenuEntry[] {
  const link = fullLink(file.link)
  return allowed(suite, t, [
    { app: 'mail', entry: { id: 'connect-mail', label: t('connect.file.mail'), icon: MailIcon, onSelect: () => startIn('mail', { subject: file.name, files: [file] }) } },
    { app: 'chat', entry: { id: 'connect-chat', label: t('connect.file.chat'), icon: MessageSquareIcon, onSelect: () => startIn('chat', { file }) } },
    { app: 'calendar', entry: { id: 'connect-event', label: t('connect.discuss'), icon: CalendarPlusIcon, onSelect: () => startIn('calendar', { title: file.name, description: link }) } },
    { app: 'projects', entry: { id: 'connect-issue', label: t('connect.issue'), icon: SquareCheckBigIcon, onSelect: () => startIn('projects', { summary: file.name, description: link }) } },
  ])
}

export type Topic = { title: string; text?: string; link?: string; people?: readonly PersonRef[] }

export type TopicApp = 'mail' | 'chat' | 'calendar' | 'projects' | 'wiki'

export function topicEntries(topic: Topic, t: Translator, suite: Suite, from?: TopicApp): MenuEntry[] {
  const link = fullLink(topic.link)
  const body = [topic.text, link].filter(Boolean).join('\n\n')
  const mail: Intents['mail'] = { to: topic.people?.filter((person) => person.email), subject: topic.title, text: body }
  return allowed(
    suite,
    t,
    [
      { app: 'calendar', entry: { id: 'connect-event', label: t('connect.event'), icon: CalendarPlusIcon, onSelect: () => startIn('calendar', { title: topic.title, description: body, guests: topic.people }) } },
      { app: 'projects', entry: { id: 'connect-issue', label: t('connect.issue'), icon: SquareCheckBigIcon, onSelect: () => startIn('projects', { summary: topic.title, description: body }) } },
      { app: 'wiki', entry: { id: 'connect-wiki', label: t('connect.wiki'), icon: BookOpenIcon, onSelect: () => startIn('wiki', { title: topic.title, text: body }) } },
      { app: 'chat', entry: { id: 'connect-chat', label: t('connect.share.chat'), icon: MessageSquareIcon, onSelect: () => startIn('chat', { text: [topic.title, link].filter(Boolean).join(' ') }) } },
      { app: 'mail', entry: { id: 'connect-mail', label: t('connect.share.mail'), icon: MailIcon, onSelect: () => startIn('mail', mail) } },
    ].filter((offer) => offer.app !== from),
  )
}
