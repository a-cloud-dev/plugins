import { useState } from 'react'
import { HashIcon, LockIcon, MessageSquareIcon, PlusIcon } from 'lucide-react'
import type { ChatRoomView } from '@/types/api'
import type { FileRef } from '@/features/connect/light'
import { useT } from '@/i18n'
import { Frame } from '@/ui/Box'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { Icon } from '@/ui/Icon'
import { RowButton, SearchField, ToggleChip } from '@/ui/kit'
import { chatActions } from './actions'
import type { ChatTranslator } from './messages'
import { FILE_ROLES, type FileRole } from './model/files'

export type SharePayload = { kind: 'file'; file: FileRef } | { kind: 'text'; text: string }

type Props = {
  payload: SharePayload
  rooms: readonly ChatRoomView[]
  activeId: string | null
  t: ChatTranslator
  onPickTextRoom: (roomId: string, text: string) => void
  onSharedFile: (roomId: string) => void
  onNewChat: () => void
  onClose: () => void
}

export function ShareToRoomDialog({ payload, rooms, activeId, t, onPickTextRoom, onSharedFile, onNewChat, onClose }: Props) {
  const core = useT()
  const [form, setForm] = useState<{ query: string; picked: string | null; role: FileRole; busy: boolean }>({ query: '', picked: null, role: 'viewer', busy: false })
  const { query, picked, role, busy } = form
  const needle = query.trim().toLowerCase()
  const eligible = rooms
    .filter((room) => !room.invited && !room.encrypted)
    .filter((room) => needle === '' || room.name.toLowerCase().includes(needle))
  const chosen = eligible.find((room) => room.id === picked) ?? eligible.find((room) => room.id === activeId) ?? eligible[0] ?? null

  const confirm = () => {
    if (!chosen) return
    if (payload.kind === 'text') {
      onPickTextRoom(chosen.id, payload.text)
      onClose()
      return
    }
    setForm((prev) => ({ ...prev, busy: true }))
    chatActions.shareFile(
      chosen.id,
      { fileId: payload.file.id, role },
      {
        onSuccess: () => {
          onSharedFile(chosen.id)
          onClose()
        },
        onFinish: () => setForm((prev) => ({ ...prev, busy: false })),
      },
    )
  }

  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={core('connect.room.title')}
      description={payload.kind === 'file' ? payload.file.name : undefined}
      closeLabel={t('chat.close')}
      width={460}
      actions={
        <DialogActions>
          <Button variant="quiet" icon={PlusIcon} onClick={onNewChat}>
            {core('connect.room.new')}
          </Button>
          <span className="flex-1" />
          <Button variant="text" onClick={onClose}>
            {t('chat.cancel')}
          </Button>
          <Button variant="filled" disabled={!chosen || busy} onClick={confirm}>
            {payload.kind === 'file' ? t('chat.files.shareGo') : core('connect.room.continue')}
          </Button>
        </DialogActions>
      }
    >
      <div className="flex flex-col gap-3">
        {payload.kind === 'text' ? (
          <Frame tone="muted" className="px-3 py-2 text-sm text-muted-foreground">
            <p className="line-clamp-3 break-words">{payload.text}</p>
          </Frame>
        ) : null}
        <SearchField label={core('connect.room.search')} placeholder={core('connect.room.search')} value={query} onChange={(next) => setForm((prev) => ({ ...prev, query: next }))} onClear={() => setForm((prev) => ({ ...prev, query: '' }))} clearLabel={t('chat.close')} />
        <div className="scroll-thin max-h-56 overflow-y-auto">
          {eligible.length === 0 ? (
            <p className="py-4 text-center text-sm text-muted-foreground">{core('connect.room.empty')}</p>
          ) : (
            <ul className="flex flex-col gap-0.5">
              {eligible.map((room) => (
                <li key={room.id}>
                  <RowButton
                    aria-current={chosen?.id === room.id ? 'true' : undefined}
                    className={chosen?.id === room.id ? 'bg-accent px-2 font-medium' : 'px-2'}
                    onClick={() => setForm((prev) => ({ ...prev, picked: room.id }))}
                  >
                    <Icon icon={room.encrypted ? LockIcon : room.kind === 'direct' ? MessageSquareIcon : HashIcon} size={16} className="shrink-0 text-muted-foreground" />
                    <span className="min-w-0 flex-1 truncate text-sm">{room.name}</span>
                  </RowButton>
                </li>
              ))}
            </ul>
          )}
        </div>
        {payload.kind === 'file' ? (
          <div className="flex flex-col gap-2 border-t border-border pt-3">
            <span className="text-xs font-medium text-muted-foreground">{t('chat.files.role')}</span>
            <div className="flex gap-2">
              {FILE_ROLES.map((value) => (
                <ToggleChip key={value} label={t(`chat.files.role.${value}`)} pressed={role === value} onChange={() => setForm((prev) => ({ ...prev, role: value }))} />
              ))}
            </div>
            <p className="text-xs text-muted-foreground">{t(`chat.files.help.${role}`)}</p>
          </div>
        ) : null}
      </div>
    </Dialog>
  )
}
