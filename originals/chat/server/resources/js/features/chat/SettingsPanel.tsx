import { useState } from 'react'
import { usePage } from '@inertiajs/react'
import { UserPlusIcon } from 'lucide-react'
import type { ChatPerson, ChatRoomDetail } from '@/types/api'
import { chatApi } from '@/http/chat'
import { AvatarPicker } from '@/ui/AvatarPicker'
import { Button } from '@/ui/Button'
import { TextField } from '@/ui/Fields'
import { notifyError } from '@/ui/hooks/snackbar'
import { Select } from '@/ui/kit'
import { chatActions, mediaPath } from './actions'
import { InviteDialog } from './InviteDialog'
import { LeaveButton } from './LeaveButton'
import { BannedRow, MemberRow } from './MemberRow'
import type { ChatTranslator } from './messages'
import { ROLES, groupMembers, notifyModeOf, type NotifyMode } from './model/roles'

type Props = { room: ChatRoomDetail; people: ChatPerson[]; t: ChatTranslator }

const MODES: readonly NotifyMode[] = ['all', 'mentions', 'mute']

export function SettingsPanel({ room, people, t }: Props) {
  const self = usePage().props.me?.username ?? null
  const [avatar, setAvatar] = useState<string | null | undefined>(undefined)
  const [inviting, setInviting] = useState(false)
  const { active, banned } = groupMembers(room.members)
  const shown = avatar === undefined ? room.avatar : avatar
  const direct = room.kind === 'dm'
  const pick = (file: File) => {
    chatApi
      .upload(file, () => undefined)
      .then((result) => setAvatar(result.mediaId))
      .catch(() => notifyError(t('chat.uploadFailed')))
  }
  const save = (data: FormData) => {
    chatActions.update(room.id, { name: String(data.get('name') ?? ''), topic: String(data.get('topic') ?? ''), avatarId: avatar === undefined ? null : avatar === null ? '' : avatar }, { onSuccess: () => setAvatar(undefined) })
  }
  return (
    <div className="scroll-thin flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto p-4">
      {direct ? null : (
        <form
          key={`${room.id}:${room.name}:${room.topic}`}
          className="flex flex-col gap-3"
          onSubmit={(event) => {
            event.preventDefault()
            save(new FormData(event.currentTarget))
          }}
        >
          <AvatarPicker name={room.name} src={shown ? mediaPath(shown) : null} changeLabel={t('chat.settings.avatarChange')} removeLabel={t('chat.settings.avatarRemove')} disabled={!room.canManage} onPick={pick} onRemove={() => setAvatar(null)} />
          <TextField label={t('chat.settings.name')} name="name" defaultValue={room.name} maxLength={120} disabled={!room.canManage} />
          <TextField label={t('chat.settings.topic')} name="topic" defaultValue={room.topic} maxLength={250} disabled={!room.canManage} />
          {room.canManage ? (
            <Button type="submit" variant="filled" compact className="self-start">
              {t('chat.settings.save')}
            </Button>
          ) : (
            <p className="text-sm text-muted-foreground">{t('chat.settings.readOnly')}</p>
          )}
        </form>
      )}
      <section className="flex flex-col gap-1">
        <h3 className="text-xs font-medium text-subtle">{t('chat.notify')}</h3>
        <Select<NotifyMode> field label={t('chat.notify')} value={notifyModeOf(room.notifications)} options={MODES.map((mode) => ({ value: mode, label: t(`chat.notify.${mode}`) }))} onChange={(mode) => chatActions.notifications(room.id, { mode })} />
      </section>
      <section className="flex flex-col gap-1">
        <div className="flex h-dense items-center">
          <h3 className="flex-1 text-xs font-medium text-subtle">
            {t('chat.members')} · {active.length}
          </h3>
          {room.canInvite && !direct ? (
            <Button variant="text" compact icon={UserPlusIcon} onClick={() => setInviting(true)}>
              {t('chat.invite')}
            </Button>
          ) : null}
        </div>
        <ul>
          {active.map((member) => (
            <MemberRow key={member.userId} roomId={room.id} member={member} self={self} canManage={room.canManage && !direct} t={t} />
          ))}
        </ul>
        {direct ? null : (
          <ul className="mt-2 flex flex-col gap-0.5 text-xs text-muted-foreground" aria-label={t('chat.roles')}>
            {ROLES.map((role) => (
              <li key={role}>{t(`chat.role.${role}.help`)}</li>
            ))}
          </ul>
        )}
      </section>
      {banned.length > 0 ? (
        <section className="flex flex-col gap-1">
          <h3 className="text-xs font-medium text-subtle">{t('chat.member.banned')}</h3>
          <ul>
            {banned.map((member) => (
              <BannedRow key={member.userId} roomId={room.id} member={member} t={t} />
            ))}
          </ul>
        </section>
      ) : null}
      <LeaveButton roomId={room.id} t={t} />
      <InviteDialog open={inviting} onOpenChange={setInviting} room={room} people={people} t={t} />
    </div>
  )
}
