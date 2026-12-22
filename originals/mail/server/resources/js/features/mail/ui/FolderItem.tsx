import type { MailboxView } from '@/types/api'
import { IconButton } from '@/ui/Button'
import { Menu } from '@/ui/Menu'
import { NavItem } from '@/ui/NavItem'
import { usePayloadDrop } from '@/ui/hooks/payloadDrag'
import type { LucideIcon } from '@/ui/Icon'
import { depthOf, destinationOf } from '../model/folders'
import { mailboxLabel, mailUrl } from '../model/nav'
import { useMailT } from '../messages'
import { FolderPlusIcon, MoreHorizontalIcon, PencilIcon, Trash2Icon } from 'lucide-react'

type Props = {
  mailbox: MailboxView
  icon: LucideIcon
  active: boolean
  onDropped: (payload: unknown, mailbox: MailboxView) => void
  onNewChild: (mailbox: MailboxView) => void
  onRename: (mailbox: MailboxView) => void
  onDelete: (mailbox: MailboxView) => void
}

export function FolderItem({ mailbox, icon, active, onDropped, onNewChild, onRename, onDelete }: Props) {
  const t = useMailT()
  const custom = mailbox.role === null
  const drop = usePayloadDrop('mail', (payload) => onDropped(payload, mailbox), destinationOf(mailbox) !== null)
  const menu = custom ? (
    <Menu
      align="end"
      trigger={<IconButton small icon={MoreHorizontalIcon} label={t('mail.folder.actions', { name: mailboxLabel(mailbox, t) })} />}
      entries={[
        { id: 'child', label: t('mail.folder.newChild'), icon: FolderPlusIcon, onSelect: () => onNewChild(mailbox) },
        { id: 'rename', label: t('mail.folder.rename'), icon: PencilIcon, onSelect: () => onRename(mailbox) },
        { kind: 'separator', id: 'sep' },
        { id: 'delete', label: t('mail.folder.delete'), icon: Trash2Icon, danger: true, onSelect: () => onDelete(mailbox) },
      ]}
    />
  ) : undefined
  return (
    <NavItem
      icon={icon}
      label={mailboxLabel(mailbox, t)}
      href={mailUrl({ folder: mailbox.id, query: '', offset: 0 })}
      active={active}
      count={mailbox.role === 'drafts' ? mailbox.total : mailbox.unseen}
      indent={depthOf(mailbox)}
      drop={drop}
      trailing={menu}
    />
  )
}
