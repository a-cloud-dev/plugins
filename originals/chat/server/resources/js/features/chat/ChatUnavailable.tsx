import { LockIcon } from 'lucide-react'
import { Button } from '@/ui/Button'
import { Empty } from '@/ui/Empty'
import { useChatT } from './messages'

export function ChatUnavailable() {
  const t = useChatT()
  return (
    <div className="h-full">
      <Empty layout="fill" role="alert" icon={LockIcon} title={t('chat.unavailable.title')} body={t('chat.unavailable.body')} action={<Button variant="filled" href="/chat">{t('chat.backToChats')}</Button>} />
    </div>
  )
}
