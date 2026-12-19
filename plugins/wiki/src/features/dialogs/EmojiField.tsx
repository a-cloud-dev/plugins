import { useT } from '@/i18n'
import { Button } from '@/ui/Button'
import { Menu } from '@/ui/Menu'
import { cn } from '@/ui/cn'
import { PlusIcon } from 'lucide-react'

export const EMOJIS = ['📚', '📖', '📝', '🏠', '🚀', '🎯', '💡', '🛠️', '🧭', '📊', '🗂️', '🔒', '👥', '⚙️', '🌱', '🧪', '📅', '✅', '⭐', '🔥', '❤️', '🎉', '📌', '🧠']

type Props = { value: string; onChange: (emoji: string) => void; allowNone?: boolean }

export function EmojiField({ value, onChange, allowNone }: Props) {
  const t = useT()
  return (
    <Menu
      trigger={
        <Button variant="neutral" aria-label={t('wiki.emoji.pick')} className="w-control px-0 text-md">
          {value || <PlusIcon className="size-4 text-muted-foreground" />}
        </Button>
      }
      entries={[
        {
          kind: 'node',
          id: 'grid',
          node: (
            <div role="group" aria-label={t('wiki.emoji.pick')} className="grid grid-cols-6 gap-0.5 p-1">
              {EMOJIS.map((emoji) => (
                <Button key={emoji} variant="quiet" aria-label={emoji} onClick={() => onChange(emoji)} className={cn('size-control p-0 text-md', emoji === value && 'bg-accent')}>
                  {emoji}
                </Button>
              ))}
            </div>
          ),
        },
        ...(allowNone ? [{ id: 'none', label: t('wiki.emoji.none'), onSelect: () => onChange('') }] : []),
      ]}
    />
  )
}
