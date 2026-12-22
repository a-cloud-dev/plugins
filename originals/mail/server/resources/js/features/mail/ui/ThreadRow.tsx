import type { MailRowView } from '@/types/api'
import { useFormat } from '@/i18n'
import { IconButton } from '@/ui/Button'
import { RowButton, Tag } from '@/ui/kit'
import { labelSignal, labelTitle } from '../model/labels'
import { beginPayloadDrag } from '@/ui/hooks/payloadDrag'
import { cn } from '@/ui/cn'
import { useMailT } from '../messages'
import { ArchiveIcon, PaperclipIcon, StarIcon, Trash2Icon } from 'lucide-react'

type Props = {
  row: MailRowView
  selected: boolean
  archiveLabel: string
  removeLabel: string
  onOpen: () => void
  onArchive: () => void
  onRemove: () => void
  onStar: () => void
  payload: unknown
}

export function ThreadRow({ row, selected, archiveLabel, removeLabel, onOpen, onArchive, onRemove, onStar, payload }: Props) {
  const t = useMailT()
  const format = useFormat()
  const unread = row.unseen > 0
  return (
    <li className="group/row relative list-none" data-selected={selected ? 'true' : undefined}>
      <RowButton
        draggable
        onDragStart={(event) => beginPayloadDrag(event, 'mail', payload)}
        aria-current={selected ? 'true' : undefined}
        onClick={onOpen}
        className={cn(
          'h-row min-h-row rounded-none border-b border-border px-4 hover:bg-accent focus-visible:bg-accent focus-visible:ring-2 focus-visible:ring-ring/40 focus-visible:ring-inset',
          selected && 'bg-selected hover:bg-selected',
        )}
      >
        <span aria-hidden="true" className={cn('size-2 shrink-0 rounded-full', unread ? 'bg-primary' : 'bg-transparent')} />
        <span className={cn('w-28 shrink-0 sm:w-36 truncate text-base', unread ? 'font-semibold text-foreground' : 'text-muted-foreground')}>
          {row.draft ? <span className="text-destructive">{t('mail.draft')}: </span> : null}
          {row.from || t('mail.unknownSender')}
          {row.count > 1 ? <span className="ml-1 text-sm font-normal text-subtle">{row.count}</span> : null}
        </span>
        <span className={cn('min-w-0 flex-1 truncate text-base', unread ? 'font-medium text-foreground' : 'text-muted-foreground')}>
          {row.subject || t('mail.noSubject')}
          <span className="font-normal text-subtle"> — {row.preview}</span>
        </span>
        {row.labels.slice(0, 2).map((name) => (
          <Tag key={name} signal={labelSignal(name)}>
            {labelTitle(name)}
          </Tag>
        ))}
        {row.flagged ? <StarIcon className="size-3.5 shrink-0 fill-signal-amber text-signal-amber" aria-label={t('mail.starred')} /> : null}
        {row.hasAttachment ? <PaperclipIcon className="size-3.5 shrink-0 text-subtle" aria-label={t('mail.hasAttachment')} /> : null}
        <time className="w-16 shrink-0 whitespace-nowrap text-right text-xs text-subtle tabular-nums group-hover/row:invisible group-focus-within/row:invisible">{format.modified(row.sentAt)}</time>
      </RowButton>
      <div className="absolute top-1/2 right-2 -translate-y-1/2 hidden items-center rounded-md bg-background shadow-xs group-hover/row:flex group-focus-within/row:flex">
        <IconButton small icon={ArchiveIcon} label={archiveLabel} onClick={onArchive} />
        <IconButton small icon={Trash2Icon} label={removeLabel} onClick={onRemove} />
        <IconButton small icon={StarIcon} filled={row.flagged} label={t('mail.star')} onClick={onStar} />
      </div>
    </li>
  )
}
