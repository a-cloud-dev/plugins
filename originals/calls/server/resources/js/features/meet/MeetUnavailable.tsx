import { VideoOffIcon } from 'lucide-react'
import { Button } from '@/ui/Button'
import { Empty } from '@/ui/Empty'
import { useMeetT } from './messages'

export function MeetUnavailable() {
  const t = useMeetT()
  return (
    <main className="grid min-h-dvh place-items-center bg-background text-foreground">
      <Empty layout="page" role="alert" icon={VideoOffIcon} title={t('meet.unavailable.title')} body={t('meet.unavailable.body')} action={<Button variant="filled" href="/meet">{t('meet.unavailable.back')}</Button>} />
    </main>
  )
}
