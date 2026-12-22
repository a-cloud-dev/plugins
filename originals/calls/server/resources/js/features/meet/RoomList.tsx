import { Link, router } from '@inertiajs/react'
import type { RoomView } from '@/types/api'
import { useFormat, useT } from '@/i18n'
import { useConnect } from '@/features/connect/light'
import { IconButton } from '@/ui/Button'
import { Icon } from '@/ui/Icon'
import { Menu } from '@/ui/Menu'
import { copyLink } from '@/ui/hooks/clipboard'
import { notify } from '@/ui/hooks/snackbar'
import { moveFocus } from '@/ui/hooks/useHotkeys'
import { useMeetT } from './messages'
import { CopyIcon, EllipsisVerticalIcon, ExternalLinkIcon, VideoIcon } from 'lucide-react'

export function RoomList({ rooms }: { rooms: RoomView[] }) {
  const t = useMeetT()
  const core = useT()
  const format = useFormat()
  const connect = useConnect()
  const copy = async (room: RoomView) => {
    if (await copyLink(room.link)) notify(t('meet.linkCopied'))
  }
  return (
    <section aria-label={t('meet.recent')}>
      <h2 className="mb-2 text-base font-semibold">{t('meet.recent')}</h2>
      {rooms.length === 0 ? (
        <p className="text-sm text-muted-foreground">{t('meet.recentEmpty')}</p>
      ) : (
        <ul
          className="divide-y divide-border border-y border-border"
          onKeyDown={(event) => {
            if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return
            event.preventDefault()
            moveFocus('[data-room-link]', event.key === 'ArrowDown' ? 1 : -1)
          }}
        >
          {rooms.map((room) => {
            const suite = connect.topic({ title: room.title || room.code, link: room.link })
            return (
              <li key={room.code} className="group flex min-h-row items-center gap-1 pr-2 hover:bg-sidebar focus-within:bg-sidebar">
                <Link href={room.link} data-room-link className="flex min-h-row min-w-0 flex-1 items-center gap-3 px-3 text-foreground no-underline outline-none focus-visible:bg-accent">
                  <Icon icon={VideoIcon} size={16} className="text-muted-foreground" />
                  <span className="min-w-0 flex-1 py-1">
                    <span className="block truncate text-sm">{room.title || t('meet.untitled')}</span>
                    <span className="block truncate text-xs text-muted-foreground sm:hidden">{room.code}</span>
                  </span>
                  <span className="ml-auto hidden truncate text-xs text-muted-foreground sm:block">
                    {room.code} · {t('meet.created', { when: format.dateTime(room.createdAt) })}
                  </span>
                </Link>
                <span className="flex items-center gap-1 opacity-0 group-focus-within:opacity-100 group-hover:opacity-100 pointer-coarse:opacity-100">
                  <IconButton small icon={CopyIcon} label={t('meet.copyLink')} onClick={() => void copy(room)} />
                  <IconButton small icon={ExternalLinkIcon} label={t('meet.open')} onClick={() => router.visit(room.link)} />
                  {suite.length > 0 ? <Menu align="end" trigger={<IconButton small icon={EllipsisVerticalIcon} label={core('connect.title')} />} entries={suite} /> : null}
                </span>
              </li>
            )
          })}
        </ul>
      )}
    </section>
  )
}
