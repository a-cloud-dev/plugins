import type { MouseEvent } from 'react'
import { Link } from '@inertiajs/react'
import type { ContactSummary } from '@/types/api'
import { IconButton } from '@/ui/Button'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { RowCheck } from '@/ui/RowCheck'
import { Tag } from '@/ui/kit'
import { cn } from '@/ui/cn'
import { useContactsT } from '../messages'
import { listName } from '../model/display'
import { hrefOf } from '../model/route'
import { ContactAvatar } from './ContactAvatar'
import { EllipsisVerticalIcon, PencilIcon, StarIcon } from 'lucide-react'

export const COLUMN = {
  email: 'hidden min-w-0 flex-2 truncate md:block',
  phone: 'hidden w-36 shrink-0 truncate md:block',
  company: 'hidden w-48 shrink-0 truncate lg:block',
  labels: 'hidden w-44 shrink-0 items-center gap-1 overflow-hidden lg:flex',
  actions: 'flex w-24 shrink-0 items-center justify-end',
}

type Props = {
  contact: ContactSummary
  selected: boolean
  selecting: boolean
  onOpen: (contact: ContactSummary) => void
  onToggle: (contact: ContactSummary) => void
  onEdit: (contact: ContactSummary) => void
  onStar: (contact: ContactSummary) => void
  canWrite: boolean
  menu: (contact: ContactSummary) => MenuEntry[]
}

export function ContactRow({ contact, selected, selecting, onOpen, onToggle, onEdit, onStar, canWrite, menu }: Props) {
  const t = useContactsT()
  const name = listName(contact) || t('con.noName')
  const stop = (event: MouseEvent) => event.stopPropagation()
  const visible = selecting || selected
  const reveal = 'md:opacity-0 md:group-focus-within/row:opacity-100 md:group-hover/row:opacity-100'
  return (
    <div
      role="listitem"
      data-row={contact.id}
      data-selected={selected}
      onClick={() => onOpen(contact)}
      onKeyDown={(event) => {
        if (!(event.target instanceof HTMLAnchorElement)) return
        if (event.key === 'x') onToggle(contact)
        else if (event.key === 'e' && canWrite) onEdit(contact)
        else if (event.key === 's' && canWrite) onStar(contact)
      }}
      className={cn('group/row flex min-h-row cursor-pointer items-center gap-3 border-b border-border px-4 py-1.5 text-sm md:h-row md:px-6 md:py-0', selected ? 'bg-selected' : 'hover:bg-sidebar')}
    >
      <span className="w-4 shrink-0" onClick={stop}>
        <RowCheck checked={selected} onChange={() => onToggle(contact)} label={t('con.select', { name })} className={visible ? undefined : reveal} />
      </span>
      <ContactAvatar name={name} size={24} photo={contact.hasPhoto ? { book: contact.addressBookId, uid: contact.uid, etag: contact.etag } : null} />
      <div className="min-w-0 flex-2">
        <Link
          href={hrefOf({ kind: 'detail', book: contact.addressBookId, uid: contact.uid })}
          data-row-link
          onClick={(event) => {
            event.preventDefault()
            event.stopPropagation()
            onOpen(contact)
          }}
          className="block truncate rounded-sm font-medium text-foreground no-underline outline-none focus-visible:ring-2 focus-visible:ring-ring/40"
        >
          {name}
        </Link>
        <span className="block truncate text-xs text-muted-foreground md:hidden">{contact.email ?? contact.phone ?? contact.organization}</span>
      </div>
      <span className={cn(COLUMN.email, 'text-muted-foreground')}>{contact.email ?? ''}</span>
      <span className={cn(COLUMN.phone, 'text-muted-foreground')}>{contact.phone ?? ''}</span>
      <span className={cn(COLUMN.company, 'text-muted-foreground')}>{contact.organization}</span>
      <span className={COLUMN.labels}>
        {contact.labels.slice(0, 2).map((label) => (
          <Tag key={label}>{label}</Tag>
        ))}
        {contact.labels.length > 2 ? <Tag>{`+${contact.labels.length - 2}`}</Tag> : null}
      </span>
      <div className={COLUMN.actions} onClick={stop}>
        {canWrite ? (
          <span className={contact.isFavorite ? 'text-signal-amber' : reveal}>
            <IconButton small icon={StarIcon} filled={contact.isFavorite} label={contact.isFavorite ? t('con.favorite.remove') : t('con.favorite.add')} aria-pressed={contact.isFavorite} onClick={() => onStar(contact)} className={contact.isFavorite ? 'text-signal-amber hover:text-signal-amber [&_svg]:text-signal-amber' : undefined} />
          </span>
        ) : null}
        <span className={cn('flex', reveal)}>
          {canWrite ? <IconButton small icon={PencilIcon} label={t('con.edit')} onClick={() => onEdit(contact)} /> : null}
          <Menu trigger={<IconButton small icon={EllipsisVerticalIcon} label={t('con.moreFor', { name })} />} entries={menu(contact)} align="end" />
        </span>
      </div>
    </div>
  )
}
