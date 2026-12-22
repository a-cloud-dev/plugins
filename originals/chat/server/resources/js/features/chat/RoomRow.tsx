import { Link } from '@inertiajs/react'
import { HashIcon } from 'lucide-react'
import type { ChatRoomView } from '@/types/api'
import { Avatar } from '@/ui/Avatar'
import { Icon } from '@/ui/Icon'
import { cn } from '@/ui/cn'
import { mediaPath, roomPath } from './actions'
import { EncryptionMark } from './EncryptionMark'
import type { ChatTranslator } from './messages'

export function RoomRow({ room, active, t }: { room: ChatRoomView; active: boolean; t: ChatTranslator }) {
  const direct = room.kind === 'dm'
  return (
    <Link data-room href={roomPath(room.id)} aria-current={active ? 'page' : undefined} title={room.preview || room.name} className={cn('flex h-row no-underline items-center gap-2 rounded-md px-2 text-base outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring/40', active ? 'bg-accent font-medium text-foreground' : room.unread > 0 ? 'font-medium text-foreground' : 'text-muted-foreground')}>
      {direct || room.avatar ? (
        <Avatar name={room.name} size={20} src={room.avatar ? mediaPath(room.avatar) : null} />
      ) : (
        <span className="flex size-5 shrink-0 items-center justify-center text-subtle">
          <Icon icon={HashIcon} size={16} />
        </span>
      )}
      <span className="min-w-0 flex-1 truncate">{room.name}</span>
      <EncryptionMark encrypted={room.encrypted} t={t} />
      {room.unread > 0 ? (
        <span className={cn('inline-flex h-5 min-w-5 shrink-0 items-center justify-center rounded-sm px-1 text-xs font-medium', room.highlights > 0 ? 'bg-primary text-primary-foreground' : 'bg-muted text-foreground')}>{room.unread > 99 ? '99+' : room.unread}</span>
      ) : null}
    </Link>
  )
}
