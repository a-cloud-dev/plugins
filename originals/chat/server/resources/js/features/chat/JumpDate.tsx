import { useState } from 'react'
import { CalendarSearchIcon } from 'lucide-react'
import { Button, IconButton } from '@/ui/Button'
import { TextField } from '@/ui/Fields'
import { Popover } from '@/ui/Popover'
import type { ChatTranslator } from './messages'
import { sinceOf } from './model/history'

type Props = { t: ChatTranslator; onJump: (since: number) => void }

export function JumpDate({ t, onJump }: Props) {
  const [open, setOpen] = useState(false)
  const go = (date: string) => {
    const since = sinceOf(date)
    if (since === null) return
    setOpen(false)
    onJump(since)
  }
  return (
    <Popover open={open} onOpenChange={setOpen} align="end" label={t('chat.jumpDate')} className="w-64 p-3" trigger={<IconButton icon={CalendarSearchIcon} label={t('chat.jumpDate')} />}>
      <form
        className="flex flex-col gap-2"
        onSubmit={(event) => {
          event.preventDefault()
          go(String(new FormData(event.currentTarget).get('date') ?? ''))
        }}
      >
        <TextField label={t('chat.jumpDateLabel')} name="date" type="date" required />
        <Button type="submit" variant="filled" compact>
          {t('chat.jumpGo')}
        </Button>
      </form>
    </Popover>
  )
}
