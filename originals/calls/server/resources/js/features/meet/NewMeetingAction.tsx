import { router } from '@inertiajs/react'
import { VideoIcon } from 'lucide-react'
import { Button } from '@/ui/Button'
import { notifyError } from '@/ui/hooks/snackbar'
import { useMeetT } from './messages'

export function NewMeetingAction({ variant }: { variant: 'raised' | 'fab' }) {
  const t = useMeetT()
  return (
    <Button variant={variant} icon={VideoIcon} onClick={() => router.post('/meet', { title: '', lobby: true }, { onHttpException: () => { notifyError(t('meet.createFailed')); return false }, onNetworkError: () => notifyError(t('meet.createFailed')) })}>
      {t('meet.new')}
    </Button>
  )
}
