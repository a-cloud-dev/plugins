import { VideoIcon } from 'lucide-react'
import { openAddress } from '@/host/link'
import { Button } from '@/ui/Button'
import type { EventFields } from '../engine/model'
import type { CalendarEnv } from '../state/env'
import { copyText } from './copy'
import { meetingOf } from './meeting'

export function JoinButton({ fields, t, onJoin }: { fields: EventFields; t: CalendarEnv['t']; onJoin?: () => void }) {
  const address = fields.status === 'cancelled' ? null : meetingOf(fields)
  if (address === null) return null
  const join = () => {
    openAddress(address).catch(() => copyText(address, t))
    onJoin?.()
  }
  return (
    <Button variant="filled" icon={VideoIcon} role="link" title={address} onClick={join}>
      {t('cal.join')}
    </Button>
  )
}
