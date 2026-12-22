import { SaveIcon, MessageSquareReplyIcon, MoreHorizontalIcon, PencilIcon, ReplyIcon, Trash2Icon } from 'lucide-react'
import type { ChatMessage } from '@/types/api'
import { useConnect } from '@/features/connect/light'
import { Frame } from '@/ui/Box'
import { IconButton } from '@/ui/Button'
import { EmojiPicker } from '@/ui/EmojiPicker'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { chatActions } from './actions'
import { canSaveToFiles } from './model/files'
import { useMessageContext } from './context'

export function menuEntries(message: ChatMessage, labels: { edit: string; remove: string; save: string }, run: { edit: () => void; remove: () => void; save: () => void }): MenuEntry[] {
  const save: MenuEntry[] = canSaveToFiles(message) ? [{ id: 'save', label: labels.save, icon: SaveIcon, onSelect: run.save }] : []
  if (!message.own || message.redacted) return save
  const editable = message.kind === 'text' || message.kind === 'emote'
  return [
    ...save,
    ...(editable ? [{ id: 'edit', label: labels.edit, icon: PencilIcon, onSelect: run.edit } satisfies MenuEntry] : []),
    { id: 'delete', label: labels.remove, icon: Trash2Icon, danger: true, onSelect: run.remove },
  ]
}

export function MessageActions({ message }: { message: ChatMessage }) {
  const { t, roomId, canSend, threadRoot, onReply, onEdit, onSave } = useMessageContext()
  const connect = useConnect()
  if (message.redacted || message.encrypted || !canSend) return null
  const own = menuEntries(message, { edit: t('chat.edit'), remove: t('chat.delete'), save: t('chat.save.menu') }, { edit: () => onEdit(message), remove: () => chatActions.remove(roomId, message.id), save: () => onSave(message) })
  const suite = message.body.trim() ? connect.topic({ title: message.body.trim().slice(0, 80), text: message.body }, 'chat') : []
  const entries: MenuEntry[] = suite.length > 0 && own.length > 0 ? [...own, { kind: 'separator', id: 'sep-connect' }, ...suite] : [...own, ...suite]
  const inThread = threadRoot !== null
  return (
    <Frame role="toolbar" aria-label={message.senderName} className="absolute -top-3 right-2 hidden items-center shadow-xs group-focus-within/message:flex group-hover/message:flex">
      <EmojiPicker label={t('chat.react')} small onPick={(key) => chatActions.react(roomId, message.id, { key })} />
      <IconButton small icon={ReplyIcon} label={t('chat.reply')} onClick={() => onReply(message)} />
      {inThread ? null : <IconButton small icon={MessageSquareReplyIcon} label={t('chat.thread')} onClick={() => chatActions.openThread(roomId, message.id)} />}
      {entries.length > 0 ? <Menu align="end" trigger={<IconButton small icon={MoreHorizontalIcon} label={t('chat.more')} />} entries={entries} /> : null}
    </Frame>
  )
}
