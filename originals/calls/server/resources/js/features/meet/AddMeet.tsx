import { useState } from 'react'
import { usePage } from '@inertiajs/react'
import { meetApi } from '@/http/meet'
import { Button } from '@/ui/Button'
import { absoluteUrl } from '@/ui/hooks/absoluteUrl'
import { notifyError } from '@/ui/hooks/snackbar'
import { useMeetT } from './messages'
import { VideoIcon } from 'lucide-react'

type Props = { title: string; location: string; onLocation: (location: string) => void }

const MEET_LINK = /\/meet\/[a-z]{3}-[a-z]{4}-[a-z]{3}\b/

export function AddMeet({ title, location, onLocation }: Props) {
  const t = useMeetT()
  const { calls } = usePage().props
  const [busy, setBusy] = useState(false)
  if (!calls) return null
  const link = location.match(MEET_LINK) ? location : null
  if (link) {
    return (
      <Button variant="tonal" icon={VideoIcon} href={link}>
        {t('meet.calendar.join')}
      </Button>
    )
  }
  const add = () => {
    setBusy(true)
    meetApi
      .createRoom({ title, lobby: true, eventUid: null })
      .then((room) => onLocation(location ? `${location} ${absoluteUrl(room.link)}` : absoluteUrl(room.link)))
      .catch(() => notifyError(t('meet.status.failed')))
      .finally(() => setBusy(false))
  }
  return (
    <Button variant="tonal" icon={VideoIcon} disabled={busy} onClick={add}>
      {t('meet.calendar.add')}
    </Button>
  )
}
