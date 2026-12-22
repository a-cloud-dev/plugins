import { Link } from '@inertiajs/react'
import { MessageSquarePlusIcon } from 'lucide-react'
import type { HomeChat } from '@/types/api'
import { startIn } from '@/features/connect/light'
import { useT } from '@/i18n'
import { Button } from '@/ui/Button'
import { Item, List } from '@/ui/List'

export function HomeChatCard({ chat }: { chat: HomeChat }) {
  const t = useT()
  return (
    <section aria-labelledby="home-chat" className="grid content-start gap-2">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-baseline gap-2">
          <h2 id="home-chat" className="text-md font-semibold">
            {t('home.chat.title')}
          </h2>
          {chat.unread > 0 ? <span className="text-xs text-muted-foreground">{t('home.chat.unread', { count: chat.unread })}</span> : null}
        </div>
        <Button variant="quiet" compact icon={MessageSquarePlusIcon} onClick={() => startIn('chat', {})}>
          {t('connect.chat')}
        </Button>
      </div>
      {chat.rooms.length === 0 ? (
        <p className="text-sm text-muted-foreground">{t('home.chat.empty')}</p>
      ) : (
        <List label={t('home.chat.title')}>
          {chat.rooms.map((room) => (
            <Item key={room.id} href={`/chat/${encodeURIComponent(room.id)}`} unread={room.unread > 0}>
              <span className="w-32 shrink-0 truncate">{room.name}</span>
              <span className="min-w-0 flex-1 truncate font-normal text-muted-foreground">{room.preview}</span>
              {room.unread > 0 ? (
                <span className="shrink-0 rounded-sm bg-primary px-1.5 text-xs font-medium text-primary-foreground tabular-nums">{room.unread}</span>
              ) : null}
            </Item>
          ))}
        </List>
      )}
      <Link href="/chat" className="inline-block text-sm text-primary hover:underline">
        {t('home.chat.open')}
      </Link>
    </section>
  )
}
