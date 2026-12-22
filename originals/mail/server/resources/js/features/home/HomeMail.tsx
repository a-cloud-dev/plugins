import { Link } from '@inertiajs/react'
import { PenSquareIcon } from 'lucide-react'
import type { HomeMail } from '@/types/api'
import { startIn } from '@/features/connect/light'
import { useFormat, useT } from '@/i18n'
import { Button } from '@/ui/Button'
import { Item, List } from '@/ui/List'
import { cn } from '@/ui/cn'

export function HomeMailCard({ mail }: { mail: HomeMail }) {
  const t = useT()
  const format = useFormat()
  return (
    <section aria-labelledby="home-mail" className="grid content-start gap-2">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-baseline gap-2">
          <h2 id="home-mail" className="text-md font-semibold">
            {t('home.mail.title')}
          </h2>
          {mail.unseen > 0 ? <span className="text-xs text-muted-foreground">{t('home.mail.unseen', { count: mail.unseen })}</span> : null}
        </div>
        <Button variant="quiet" compact icon={PenSquareIcon} onClick={() => startIn('mail', {})}>
          {t('connect.mail')}
        </Button>
      </div>
      {mail.latest.length === 0 ? (
        <p className="text-sm text-muted-foreground">{t('home.mail.empty')}</p>
      ) : (
        <List label={t('home.mail.title')}>
          {mail.latest.map((row) => (
            <Item key={row.threadId} href={`/mail/folders/${row.mailboxId}?thread=${row.threadId}`} unread={row.unseen > 0}>
              <span className={cn('size-2 shrink-0 rounded-full', row.unseen > 0 ? 'bg-primary' : 'bg-transparent')} aria-hidden />
              <span className="w-32 shrink-0 truncate">{row.from}</span>
              <span className="min-w-0 flex-1 truncate">{row.subject}</span>
              <span className="shrink-0 text-xs text-muted-foreground">{format.modified(row.sentAt)}</span>
            </Item>
          ))}
        </List>
      )}
      <Link href="/mail" className="inline-block text-sm text-primary hover:underline">
        {t('home.mail.open')}
      </Link>
    </section>
  )
}
