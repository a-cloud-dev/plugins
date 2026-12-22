import { Form, router } from '@inertiajs/react'
import type { JoinState, MeetAccess, RoomView } from '@/types/api'
import { useT } from '@/i18n'
import { serverError } from '@/i18n/serverErrors'
import { AuthLayout } from '@/features/auth/light'
import { Button } from '@/ui/Button'
import { TextField } from '@/ui/Fields'
import { Icon } from '@/ui/Icon'
import { openMeetStream } from '@/http/meetStream'
import { useSubscription } from '@/ui/hooks/useSubscription'
import { useMeetT } from './messages'
import { LoaderCircleIcon, UserIcon, VideoIcon } from 'lucide-react'

export function GuestGate({ room, access }: { room: RoomView; access: MeetAccess }) {
  const t = useMeetT()
  const core = useT()
  const state: JoinState = access.state
  useSubscription((notify) => openMeetStream(room.code, notify), () => router.reload({ only: ['access'] }), state === 'waiting')
  const title = room.title || t('meet.untitled')
  if (state === 'waiting') {
    return (
      <AuthLayout title={t('meet.waiting.title')} subtitle={t('meet.waiting.lead')}>
        <div className="flex w-full flex-col gap-3">
          <p className="m-0 flex items-center justify-center gap-2 text-center text-sm text-muted-foreground" role="status">
            <Icon icon={LoaderCircleIcon} size={16} className="animate-spin" />
            {title}
          </p>
          <Button variant="text" onClick={() => router.visit('/')}>
            {t('meet.waiting.cancel')}
          </Button>
        </div>
      </AuthLayout>
    )
  }
  if (state === 'denied') {
    return (
      <AuthLayout title={t('meet.denied.title')} subtitle={t('meet.denied.lead')}>
        <div className="flex w-full flex-col gap-3">
          <Button variant="tonal" onClick={() => router.visit(room.link)}>
            {t('meet.denied.back')}
          </Button>
        </div>
      </AuthLayout>
    )
  }
  return (
    <AuthLayout title={t('meet.guest.title')} subtitle={`${title} · ${t('meet.guest.lead')}`}>
      <Form action={`/meet/${room.code}/guest`} method="post" className="flex w-full flex-col gap-3" transform={(data) => ({ name: String(data.name ?? '').trim() })}>
        {({ errors, processing }) => (
          <>
            <TextField name="name" label={t('meet.guest.name')} autoComplete="name" autoFocus required error={serverError(core, errors.name)} />
            <Button type="submit" variant="filled" icon={VideoIcon} disabled={processing}>
              {t('meet.guest.ask')}
            </Button>
            <p className="m-0 text-center text-sm text-muted-foreground">
              <Icon icon={UserIcon} size={16} /> {t('meet.guest.or')}{' '}
              <Button variant="text" compact href={`/login`}>
                {t('meet.guest.signIn')}
              </Button>
            </p>
          </>
        )}
      </Form>
    </AuthLayout>
  )
}
