import { useState } from 'react'
import { LoaderCircleIcon, MessagesSquareIcon, PlusIcon } from 'lucide-react'
import { Empty } from '@/ui/Empty'
import { Icon } from '@/ui/Icon'
import type { ChatNotificationView, ChatRoomView } from '@/types/api'
import { Button } from '@/ui/Button'
import { moveFocus } from '@/ui/hooks/useHotkeys'
import { NavSection, SearchField } from '@/ui/kit'
import type { ChatTranslator } from './messages'
import { Notifications } from './Notifications'
import { RoomRow } from './RoomRow'
import { splitRooms } from './model/rooms'

type Props = { rooms: ChatRoomView[]; activeId: string | null; notifications: ChatNotificationView[]; pushEnabled: boolean; online: boolean; t: ChatTranslator; onCreate: () => void }

export function RoomList({ rooms, activeId, notifications, pushEnabled, online, t, onCreate }: Props) {
  const [query, setQuery] = useState('')
  const { invites, direct, groups } = splitRooms(rooms, query)
  const section = (title: string, list: ChatRoomView[]) =>
    list.length > 0 ? (
      <NavSection title={title}>
        {list.map((room) => (
          <RoomRow key={room.id} room={room} active={room.id === activeId} t={t} />
        ))}
      </NavSection>
    ) : null
  return (
    <nav aria-label={t('chat.title')} className="flex flex-col gap-2" onKeyDown={(event) => (event.key === 'ArrowDown' || event.key === 'ArrowUp') && moveFocus('[data-room]', event.key === 'ArrowDown' ? 1 : -1, '[data-room][aria-current]') ? event.preventDefault() : undefined}>
      {online ? null : (
        <p role="status" title={t('chat.offline')} className="flex items-center gap-2 px-2 text-xs text-muted-foreground">
          <Icon icon={LoaderCircleIcon} size={12} className="animate-spin" />
          {t('chat.reconnecting')}
        </p>
      )}
      <Notifications items={notifications} pushEnabled={pushEnabled} t={t} />
      <div>
        <SearchField label={t('chat.search')} placeholder={t('chat.search')} value={query} onChange={setQuery} onClear={() => setQuery('')} clearLabel={t('chat.close')} />
      </div>
      <div className="flex flex-col gap-1">
        {section(t('chat.invites'), invites)}
        {section(t('chat.direct'), direct)}
        {section(t('chat.rooms'), groups)}
        {rooms.length === 0 ? <Empty layout="note" icon={MessagesSquareIcon} title={t('chat.noRooms')} body={t('chat.noRooms.body')} action={<Button variant="filled" compact icon={PlusIcon} onClick={onCreate}>{t('chat.new')}</Button>} /> : null}
      </div>
    </nav>
  )
}
