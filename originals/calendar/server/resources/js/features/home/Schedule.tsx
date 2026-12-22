import { Link } from '@inertiajs/react'
import { isActiveHref } from '@/http/href'
import { EllipsisVerticalIcon } from 'lucide-react'
import { useLocale, useT } from '@/i18n'
import { useConnect } from '@/features/connect/light'
import { Button, IconButton } from '@/ui/Button'
import { Menu } from '@/ui/Menu'
import { cn } from '@/ui/cn'
import { clock, relative } from './format'
import type { HomeEvent, HomeEvents } from './types'

const JOIN_WINDOW_MS = 15 * 60_000

function status(event: HomeEvent, now: number): 'past' | 'now' | 'later' {
  if (event.finished || event.endMs <= now) return 'past'
  if (event.startMs <= now) return 'now'
  return 'later'
}

function eventHref(event: HomeEvent): string {
  const slash = event.id.indexOf('/')
  const uid = slash >= 0 ? event.id.slice(slash + 1) : event.id
  const d = new Date(event.startMs)
  const day = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`
  return `/calendar?event=${encodeURIComponent(uid)}&day=${day}`
}

export function Schedule({ events, now }: { events: HomeEvents; now: number }) {
  const t = useT()
  const locale = useLocale()
  const connect = useConnect()
  const upcoming = events.items.filter((event) => event.endMs > now || event.allDay)
  const next = upcoming.find((event) => !event.allDay && event.startMs > now)
  return (
    <section aria-labelledby="home-next">
      <h2 id="home-next" className="mb-2 text-base font-semibold">
        {t(events.day === 'today' ? 'home.next.today' : 'home.next.tomorrow')}
      </h2>
      {events.items.length === 0 && !events.tomorrow ? (
        <p className="text-sm text-muted-foreground">{t('home.next.none')}</p>
      ) : (
        <ul className="divide-y divide-border">
          {events.items.map((event) => {
            const state = status(event, now)
            const isNext = next?.id === event.id
            const joinable = event.joinUrl && (state === 'now' || (event.startMs > now && event.startMs - now <= JOIN_WINDOW_MS))
            const suite = connect.topic({ title: event.title, text: event.location || undefined, link: event.joinUrl ?? eventHref(event) }, 'calendar')
            return (
              <li key={event.id} className={cn('group flex min-h-row items-center gap-2 -mx-2 px-2 py-1 hover:bg-sidebar focus-within:bg-sidebar', state === 'past' && 'text-muted-foreground')}>
                <Link href={eventHref(event)} className="flex min-w-0 flex-1 items-center gap-3 text-inherit no-underline outline-none">
                  <span className={cn('w-16 shrink-0 text-sm tabular-nums', state === 'now' ? 'font-medium text-primary' : 'text-muted-foreground')}>{event.allDay ? t('home.allDay') : clock(event.startMs, locale)}</span>
                  <span className="min-w-0 flex-1">
                    <span className={cn('block truncate text-sm', (state === 'now' || isNext) && 'font-medium')}>{event.title}</span>
                    {event.location !== '' ? <span className="block truncate text-xs text-muted-foreground">{event.location}</span> : null}
                  </span>
                </Link>
                <span className="flex items-center gap-2">
                  {state === 'now' ? <span className="text-xs font-medium text-primary">{t('home.now')}</span> : isNext ? <span className="text-xs text-muted-foreground">{relative(event.startMs, now, locale)}</span> : null}
                  {joinable && event.joinUrl && isActiveHref(event.joinUrl) ? (
                    <Button variant="filled" compact href={event.joinUrl}>
                      {t('home.join')}
                    </Button>
                  ) : null}
                  {suite.length > 0 ? (
                    <span className="opacity-0 group-focus-within:opacity-100 group-hover:opacity-100 pointer-coarse:opacity-100">
                      <Menu align="end" trigger={<IconButton small icon={EllipsisVerticalIcon} label={t('connect.title')} />} entries={suite} />
                    </span>
                  ) : null}
                </span>
              </li>
            )
          })}
        </ul>
      )}
      {events.tomorrow && upcoming.length === 0 ? <p className="mt-2 text-sm text-muted-foreground">{t('home.next.tomorrowAt', { time: clock(events.tomorrow.startMs, locale), title: events.tomorrow.title })}</p> : null}
      <Link href="/calendar" className="mt-2 inline-block text-sm text-primary hover:underline">
        {t('home.openCalendar')}
      </Link>
    </section>
  )
}
