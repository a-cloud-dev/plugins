import { BanIcon, MoreHorizontalIcon, UserMinusIcon, UserCheckIcon } from 'lucide-react'
import type { ChatMember } from '@/types/api'
import { Avatar } from '@/ui/Avatar'
import { IconButton } from '@/ui/Button'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { Select, Tag } from '@/ui/kit'
import { chatActions } from './actions'
import type { ChatTranslator } from './messages'
import { ROLES, canChangeRole, canModerate, roleOf, type Role } from './model/roles'

type Props = { roomId: string; member: ChatMember; self: string | null; canManage: boolean; t: ChatTranslator }

export function MemberRow({ roomId, member, self, canManage, t }: Props) {
  const role = roleOf(member)
  const options = ROLES.map((value) => ({ value, label: t(`chat.role.${value}`) }))
  const entries: MenuEntry[] = canModerate(member, self, canManage)
    ? [
        ...(member.membership === 'join' ? [{ id: 'remove', label: t('chat.member.remove'), icon: UserMinusIcon, onSelect: () => chatActions.kick(roomId, member.username) } satisfies MenuEntry] : []),
        { id: 'ban', label: t('chat.member.ban'), icon: BanIcon, danger: true, onSelect: () => chatActions.ban(roomId, member.username) },
      ]
    : []
  return (
    <li className="flex h-row items-center gap-2">
      <Avatar name={member.name} size={20} />
      <span className="min-w-0 flex-1 truncate text-base">{member.name}</span>
      {member.membership === 'invite' ? <Tag>{t('chat.invites')}</Tag> : null}
      {member.membership === 'join' && canChangeRole(member, self, canManage) ? (
        <Select<Role> field label={t('chat.member.role', { name: member.name })} value={role} options={options} onChange={(next) => chatActions.setRole(roomId, member.username, { role: next })} />
      ) : member.membership === 'join' && role !== 'member' ? (
        <Tag strong>{t(`chat.role.${role}`)}</Tag>
      ) : null}
      {entries.length > 0 ? <Menu align="end" trigger={<IconButton small icon={MoreHorizontalIcon} label={t('chat.member.actions', { name: member.name })} />} entries={entries} /> : null}
    </li>
  )
}

export function BannedRow({ roomId, member, t }: { roomId: string; member: ChatMember; t: ChatTranslator }) {
  return (
    <li className="flex h-row items-center gap-2">
      <Avatar name={member.name} size={20} />
      <span className="min-w-0 flex-1 truncate text-base text-muted-foreground">{member.name}</span>
      <IconButton small icon={UserCheckIcon} label={t('chat.member.unban')} onClick={() => chatActions.unban(roomId, member.username)} />
    </li>
  )
}
