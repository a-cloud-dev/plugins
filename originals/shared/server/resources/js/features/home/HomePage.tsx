import { usePage } from '@inertiajs/react'
import { useLocale, useT } from '@/i18n'
import { Page } from '@/ui/Page'
import { useMinuteClock } from '@/ui/hooks/useMinuteClock'
import { cn } from '@/ui/cn'
import { HomeIssues } from '@/features/projects/light'
import { AdminNotes } from './AdminNotes'
import { AppsRow } from './AppsRow'
import { Continue } from './Continue'
import { longDate } from './format'
import { greetingOf } from './Greeting'
import { Onboarding } from './Onboarding'
import { Schedule } from './Schedule'
import { Waiting } from './Waiting'
import { WikiToday } from './WikiToday'
import { HomeChatCard } from './HomeChat'
import { HomeMailCard } from './HomeMail'
import type { HomeChat, HomeMail, HomeView } from './types'

export function HomePage({ home, mail, chat }: { home: HomeView; mail?: HomeMail | null; chat?: HomeChat | null }) {
  const t = useT()
  const locale = useLocale()
  const { me, calls, instance, access } = usePage().props
  const now = useMinuteClock()
  const waiting = home.waiting ?? []
  const recent = home.recent ?? []
  const events = home.events
  const wiki = home.wiki ?? []
  const empty = (events?.items.length ?? 0) === 0 && waiting.length === 0 && recent.length === 0 && wiki.length === 0 && home.issues.length === 0 && mail === null && chat === null
  return (
    <Page title={greetingOf(t, me?.displayName ?? '', now)} lead={longDate(now, locale)}>
      {home.notes && home.notes.length > 0 ? <AdminNotes notes={home.notes} /> : null}
      {empty ? (
        <Onboarding />
      ) : (
        <>
          <div className={cn('mb-8 grid gap-x-12 gap-y-6', waiting.length > 0 && events ? 'md:grid-cols-2' : 'grid-cols-1')}>
            {events ? <Schedule events={events} now={now} /> : null}
            {waiting.length > 0 ? <Waiting items={waiting} /> : null}
          </div>
          {mail || chat ? (
            <div className={cn('mb-8 grid gap-x-12 gap-y-6', mail && chat ? 'md:grid-cols-2' : 'grid-cols-1')}>
              {mail ? <HomeMailCard mail={mail} /> : null}
              {chat ? <HomeChatCard chat={chat} /> : null}
            </div>
          ) : null}
          {home.issues.length > 0 ? (
            <div className="mb-8">
              <HomeIssues issues={home.issues} title={t('shell.companion.tasks')} />
            </div>
          ) : null}
          {wiki.length > 0 ? (
            <div className="mb-8">
              <WikiToday pages={wiki} />
            </div>
          ) : null}
          {recent.length > 0 ? (
            <div className="mb-8">
              <Continue entries={recent} />
            </div>
          ) : null}
        </>
      )}
      <div className={empty ? 'mt-12' : undefined}>
        <AppsRow isAdmin={me?.isAdmin === true} calls={calls} disabled={instance?.disabledApps} access={access} />
      </div>
    </Page>
  )
}
