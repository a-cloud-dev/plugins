import { useState } from 'react'
import type { ChatPerson, ChatRoomDetail } from '@/types/api'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { chatActions } from './actions'
import type { ChatTranslator } from './messages'
import { PeoplePicker } from './PeoplePicker'
import { toggled } from './model/rooms'

type Props = { open: boolean; onOpenChange: (open: boolean) => void; room: ChatRoomDetail; people: ChatPerson[]; t: ChatTranslator }

export function InviteDialog({ open, onOpenChange, room, people, t }: Props) {
  const [picked, setPicked] = useState<string[]>([])
  const [busy, setBusy] = useState(false)
  const inside = room.members.filter((member) => member.membership === 'join' || member.membership === 'invite').map((member) => member.username)
  const invite = () => {
    const [username, ...rest] = picked
    if (username === undefined) {
      onOpenChange(false)
      return
    }
    setBusy(true)
    chatActions.invite(room.id, { username }, {
      onSuccess: () => {
        setPicked(rest)
        if (rest.length === 0) onOpenChange(false)
      },
      onFinish: () => setBusy(false),
    })
  }
  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      title={t('chat.inviteTitle', { room: room.name })}
      closeLabel={t('chat.close')}
      actions={
        <DialogActions>
          <Button variant="text" onClick={() => onOpenChange(false)}>
            {t('chat.cancel')}
          </Button>
          <Button variant="filled" disabled={picked.length === 0 || busy} onClick={invite}>
            {t('chat.inviteSend')}
          </Button>
        </DialogActions>
      }
    >
      <PeoplePicker people={people} exclude={inside} selected={picked} t={t} onToggle={(username) => setPicked(toggled(picked, username, false))} />
    </Dialog>
  )
}
