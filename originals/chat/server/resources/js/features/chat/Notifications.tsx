import { Link } from '@inertiajs/react'
import { BellIcon } from 'lucide-react'
import type { ChatNotificationView } from '@/types/api'
import { Icon } from '@/ui/Icon'
import { Popover } from '@/ui/Popover'
import { RowButton, Tag } from '@/ui/kit'
import { cn } from '@/ui/cn'
import { roomPath } from './actions'
import { timeText } from './clock'
import type { ChatTranslator } from './messages'

type Props = { items: ChatNotificationView[]; pushEnabled: boolean; t: ChatTranslator }

export function Notifications({ items, pushEnabled, t }: Props) {
  const unread = items.filter((item) => !item.read).length
  return (
    <Popover
      side="right"
      align="start"
      size="menu"
      flush
      label={t('chat.notifications')}
      trigger={
        <RowButton className="h-row gap-2 rounded-md px-2 text-base text-muted-foreground">
          <Icon icon={BellIcon} size={16} />
          <span className="flex-1">{t('chat.notifications')}</span>
          {unread > 0 ? <Tag strong>{unread}</Tag> : null}
        </RowButton>
      }
    >
      <h2 className="flex h-row items-center border-b border-border px-3 text-sm font-semibold">{t('chat.notifications')}</h2>
      <ul className="scroll-thin max-h-96 overflow-y-auto">
        {items.length === 0 ? <li className="px-3 py-3 text-sm text-muted-foreground">{t('chat.notifications.empty')}</li> : null}
        {items.map((item) => (
          <li key={item.eventId} className="border-b border-border last:border-b-0">
            <Link href={roomPath(item.roomId)} className={cn('flex flex-col gap-0.5 px-3 py-2 text-sm no-underline hover:bg-accent', !item.read && 'bg-selected')}>
              <span className="flex items-baseline gap-2">
                <span className="font-medium">{item.senderName}</span>
                <span className="min-w-0 flex-1 truncate text-xs text-muted-foreground">{t('chat.notifications.in', { room: item.roomName })}</span>
                <time className="text-xs text-subtle">{timeText(item.at, t.locale)}</time>
              </span>
              <span className="truncate text-muted-foreground">{item.body}</span>
            </Link>
          </li>
        ))}
      </ul>
      {pushEnabled ? <p className="border-t border-border px-3 py-2 text-xs text-muted-foreground">{t('chat.pushOn')}</p> : null}
    </Popover>
  )
}
