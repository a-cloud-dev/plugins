import { useState } from 'react'
import { UserPlusIcon } from 'lucide-react'
import type { ChatPerson, ChatRoomDetail } from '@/types/api'
import { Avatar } from '@/ui/Avatar'
import { Button } from '@/ui/Button'
import { Tag } from '@/ui/kit'
import { InviteDialog } from './InviteDialog'
import { LeaveButton } from './LeaveButton'
import type { ChatTranslator } from './messages'
import { roleOf } from './model/roles'

type Props = { room: ChatRoomDetail; people: ChatPerson[]; t: ChatTranslator }

export function DetailsPanel({ room, people, t }: Props) {
  const [inviting, setInviting] = useState(false)
  const members = room.members.filter((member) => member.membership === 'join' || member.membership === 'invite')
  const direct = room.kind === 'dm'
  return (
    <div className="scroll-thin flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-4">
      {room.topic !== '' ? (
        <section>
          <h3 className="mb-1 text-xs font-medium text-subtle">{t('chat.topicLabel')}</h3>
          <p className="text-base whitespace-pre-wrap">{room.topic}</p>
        </section>
      ) : null}
      <section className="flex flex-col gap-1">
        <div className="flex h-dense items-center">
          <h3 className="flex-1 text-xs font-medium text-subtle">
            {t('chat.members')} · {members.length}
          </h3>
          {room.canInvite && !direct ? (
            <Button variant="text" compact icon={UserPlusIcon} onClick={() => setInviting(true)}>
              {t('chat.invite')}
            </Button>
          ) : null}
        </div>
        <ul>
          {members.map((member) => (
            <li key={member.userId} className="flex h-row items-center gap-2">
              <Avatar name={member.name} size={20} />
              <span className="min-w-0 flex-1 truncate text-base">{member.name}</span>
              {member.membership === 'invite' ? <Tag>{t('chat.invites')}</Tag> : !direct && roleOf(member) !== 'member' ? <Tag strong>{t(`chat.role.${roleOf(member)}`)}</Tag> : null}
            </li>
          ))}
        </ul>
      </section>
      <LeaveButton roomId={room.id} t={t} />
      <InviteDialog open={inviting} onOpenChange={setInviting} room={room} people={people} t={t} />
    </div>
  )
}
