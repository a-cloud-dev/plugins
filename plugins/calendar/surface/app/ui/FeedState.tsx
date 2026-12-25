import { useState } from 'react'
import { RefreshCwIcon } from 'lucide-react'
import type { FeedTrouble } from '@/host/api'
import { Button } from '@/ui/Button'
import { notifyError } from '@/ui/hooks/snackbar'
import { feedsApi } from '../data/feeds'
import type { CalendarInfo } from '../engine/model'
import { dayNumberOf, zoneTable } from '../engine/time'
import { useEnv } from '../state/env'

const DAYS = 'days:'

type Props = { calendar: string; feed: NonNullable<CalendarInfo['feed']> }

export function isTrouble(text: string): text is FeedTrouble {
  return ['refused', 'silent', 'missing', 'unreadable', 'large'].includes(text)
}

export function FeedState({ calendar, feed: given }: Props) {
  const { t, fmt, store, reload, displayZone } = useEnv()
  const [feed, setFeed] = useState(given)
  const [isReading, setReading] = useState(false)
  const at = feed.read * 1000
  const day = dayNumberOf(zoneTable(displayZone).instantToLocal(at))
  const read = () => {
    setReading(true)
    feedsApi
      .read(calendar)
      .then((calendars) => {
        store.setCalendars(calendars)
        setFeed(calendars.find((one) => one.id === calendar)?.feed ?? feed)
        reload()
      })
      .catch(() => notifyError(t('cal.toast.failed')))
      .finally(() => setReading(false))
  }
  return (
    <div className="grid gap-1 border-t border-border pt-3 text-sm">
      <span className="break-all text-muted-foreground">{feed.address.startsWith(DAYS) ? t('cal.sub.days.from') : feed.address}</span>
      {isTrouble(feed.failed) ? <span role="alert" className="text-destructive">{t(`cal.sub.${feed.failed}`)}</span> : null}
      <span className="flex flex-wrap items-center justify-between gap-2">
        {t('cal.sub.read', { when: `${fmt.dayMedium(day)}, ${fmt.time(at)}` })}
        <Button compact variant="neutral" icon={RefreshCwIcon} disabled={isReading} onClick={read}>{t('cal.sub.again')}</Button>
      </span>
    </div>
  )
}
