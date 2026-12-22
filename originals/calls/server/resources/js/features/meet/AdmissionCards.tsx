import { router } from '@inertiajs/react'
import type { GuestRequestView } from '@/types/api'
import { Avatar } from '@/ui/Avatar'
import { Frame } from '@/ui/Box'
import { Button } from '@/ui/Button'
import { useMeetT } from './messages'

export function AdmissionCards({ code, requests }: { code: string; requests: GuestRequestView[] }) {
  const t = useMeetT()
  const decide = (id: number, admit: boolean) => router.put(`/meet/${code}/requests/${id}`, { admit }, { only: ['access'], preserveScroll: true, preserveState: true })
  if (requests.length === 0) return null
  return (
    <div className="absolute top-4 left-1/2 z-10 flex w-11/12 max-w-md -translate-x-1/2 flex-col gap-2" role="status" aria-live="polite">
      {requests.map((request) => (
        <Frame key={request.id} tone="elevated" className="flex items-center gap-3 px-4 py-3">
          <Avatar name={request.name} id={request.id} size={36} />
          <span className="min-w-0 flex-1 text-sm">{t('meet.request.one', { name: request.name })}</span>
          <Button variant="text" compact onClick={() => decide(request.id, false)}>
            {t('meet.request.deny')}
          </Button>
          <Button variant="filled" compact onClick={() => decide(request.id, true)}>
            {t('meet.request.admit')}
          </Button>
        </Frame>
      ))}
    </div>
  )
}
