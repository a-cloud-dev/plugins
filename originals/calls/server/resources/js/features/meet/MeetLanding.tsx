import { Form, router } from '@inertiajs/react'
import { VideoIcon } from 'lucide-react'
import type { MeetHome } from '@/types/api'
import { Button } from '@/ui/Button'
import { Card } from '@/ui/Card'
import { TextField } from '@/ui/Fields'
import { Page } from '@/ui/Page'
import { useAppPrimary } from '@/ui/hooks/appBar'
import { notifyError } from '@/ui/hooks/snackbar'
import { NewMeetingAction } from './NewMeetingAction'
import { RoomList } from './RoomList'
import { useMeetT } from './messages'

function codeProblem(t: ReturnType<typeof useMeetT>, problem: string | undefined): string | null {
  if (!problem) return null
  return problem === 'code_unknown' ? t('meet.codeUnknown') : t('meet.codeInvalid')
}

export function MeetLanding({ meet }: { meet: MeetHome }) {
  const t = useMeetT()
  useAppPrimary({
    label: t('meet.new'),
    icon: VideoIcon,
    run: () =>
      router.post(
        '/meet',
        { title: '', lobby: true },
        {
          onHttpException: () => {
            notifyError(t('meet.createFailed'))
            return false
          },
          onNetworkError: () => notifyError(t('meet.createFailed')),
        },
      ),
  })
  return (
    <Page title={t('meet.heading')} lead={t('meet.lead')}>
      <div className="mb-8 grid gap-6 sm:grid-cols-2">
        <Card title={t('meet.landing.start')}>
          <div>
            <NewMeetingAction variant="raised" />
          </div>
        </Card>
        <Card title={t('meet.landing.join')}>
          <Form action="/meet/join" method="post" transform={(data) => ({ code: String(data.code ?? '').trim() })} className="flex items-start gap-2">
            {({ errors, processing }) => (
              <>
                <TextField name="code" label={t('meet.codeLabel')} autoComplete="off" error={codeProblem(t, errors.code)} />
                <Button type="submit" variant="filled" className="mt-5" disabled={processing}>
                  {t('meet.joinAction')}
                </Button>
              </>
            )}
          </Form>
        </Card>
      </div>
      <RoomList rooms={meet.rooms} />
    </Page>
  )
}
