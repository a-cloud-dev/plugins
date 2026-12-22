import { useReducer } from 'react'
import type { ChatPerson } from '@/types/api'
import { Button } from '@/ui/Button'
import { LockIcon, LockOpenIcon } from 'lucide-react'
import { Icon } from '@/ui/Icon'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { Checkbox, TextField } from '@/ui/Fields'
import { ToggleChip } from '@/ui/kit'
import { chatActions } from './actions'
import type { ChatTranslator } from './messages'
import { PeoplePicker } from './PeoplePicker'
import { initialNewChat, newChatReady, newChatReducer } from './model/newChat'

type Props = { open: boolean; onOpenChange: (open: boolean) => void; people: ChatPerson[]; t: ChatTranslator; initialMembers?: readonly string[] }

export function NewChatDialog({ open, onOpenChange, people, t, initialMembers = [] }: Props) {
  const [state, dispatch] = useReducer(newChatReducer, initialMembers, initialNewChat)
  const { direct, name, topic, members, encrypted } = state
  const changeOpen = (next: boolean) => {
    if (!next) dispatch({ type: 'reset' })
    onOpenChange(next)
  }
  const submit = () => {
    dispatch({ type: 'busy', busy: true })
    chatActions.create({ name: direct ? '' : name.trim(), topic: topic.trim(), members, direct, encrypted }, { onSuccess: () => changeOpen(false), onFinish: () => dispatch({ type: 'busy', busy: false }) })
  }
  return (
    <Dialog
      open={open}
      onOpenChange={changeOpen}
      title={t('chat.newTitle')}
      closeLabel={t('chat.close')}
      actions={
        <DialogActions>
          <Button variant="text" onClick={() => changeOpen(false)}>
            {t('chat.cancel')}
          </Button>
          <Button variant="filled" disabled={!newChatReady(state)} onClick={submit}>
            {direct ? t('chat.start') : t('chat.create')}
          </Button>
        </DialogActions>
      }
    >
      <div className="flex flex-col gap-3">
        <div className="flex gap-2">
          <ToggleChip label={t('chat.kind.direct')} pressed={direct} onChange={() => dispatch({ type: 'kind', direct: true })} />
          <ToggleChip label={t('chat.kind.group')} pressed={!direct} onChange={() => dispatch({ type: 'kind', direct: false })} />
        </div>
        <div className="space-y-1">
          <Checkbox label={t('chat.encrypt')} checked={encrypted} disabled={state.busy} onChange={(event) => dispatch({ type: 'encryption', encrypted: event.target.checked })} />
          <p className="flex items-start gap-1.5 text-sm text-muted-foreground" data-plain={!encrypted || undefined}>
            <Icon icon={encrypted ? LockIcon : LockOpenIcon} size={14} className="mt-0.5 shrink-0" />
            {encrypted ? t('chat.encrypt.help') : direct ? t('chat.plain.dm') : t('chat.plain.room')}
          </p>
        </div>
        {direct ? null : (
          <>
            <TextField label={t('chat.roomName')} value={name} maxLength={120} onChange={(event) => dispatch({ type: 'name', name: event.target.value })} />
            <TextField label={t('chat.topic')} value={topic} maxLength={250} onChange={(event) => dispatch({ type: 'topic', topic: event.target.value })} />
          </>
        )}
        <PeoplePicker people={people} selected={members} t={t} onToggle={(username) => dispatch({ type: 'toggle', username })} />
      </div>
    </Dialog>
  )
}
