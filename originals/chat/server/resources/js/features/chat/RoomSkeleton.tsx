import { Skeleton } from '@/ui/Skeleton'
import type { ChatTranslator } from './messages'

export function RoomSkeleton({ t }: { t: ChatTranslator }) {
  return (
    <section role="status" aria-busy="true" aria-label={t('chat.loadingRoom')} className="flex min-w-0 flex-1 flex-col">
      <div className="flex h-toolbar shrink-0 items-center gap-2 border-b border-border px-4">
        <Skeleton width={24} height={24} className="rounded-full" />
        <Skeleton width={160} />
      </div>
      <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-hidden p-4">
        {Array.from({ length: 6 }, (_, index) => (
          <div key={index} className="flex gap-3">
            <Skeleton width={32} height={32} className="shrink-0 rounded-full" />
            <Skeleton rows={index % 2 === 0 ? 2 : 1} className="flex-1" />
          </div>
        ))}
      </div>
    </section>
  )
}
