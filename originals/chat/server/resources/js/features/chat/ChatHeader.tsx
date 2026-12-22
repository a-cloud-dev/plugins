import { ArrowLeftIcon, HashIcon, InfoIcon, MoreHorizontalIcon, PhoneIcon, PhoneOffIcon, SearchIcon, SettingsIcon, VideoIcon } from 'lucide-react'
import type { ChatRoomDetail } from '@/types/api'
import { Avatar } from '@/ui/Avatar'
import { Button, IconButton, IconLink } from '@/ui/Button'
import { Icon } from '@/ui/Icon'
import { notify } from '@/ui/hooks/snackbar'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { mediaPath } from './actions'
import { EncryptionMark } from './EncryptionMark'
import type { ChatTranslator } from './messages'
import type { PanelId } from './model/roomState'

type Props = { room: ChatRoomDetail; t: ChatTranslator; narrow: boolean; calls: boolean; bare?: boolean; inCall: boolean; detailsOpen: boolean; onToggleDetails: () => void; onOpenPanel: (panel: PanelId) => void; onSearch: () => void; onCall: (video: boolean) => void }

export function ChatHeader({ room, t, narrow, calls, bare = false, inCall, detailsOpen, onToggleDetails, onOpenPanel, onSearch, onCall }: Props) {
  const direct = room.kind === 'dm'
  const members = room.members.filter((member) => member.membership === 'join').length
  const entries: MenuEntry[] = [
    ...(room.call.available ? [{ id: 'audio', label: t('chat.call.audio'), icon: PhoneIcon, disabled: inCall, onSelect: () => onCall(false) } satisfies MenuEntry, { id: 'video', label: t('chat.call.video'), icon: VideoIcon, disabled: inCall, onSelect: () => onCall(true) } satisfies MenuEntry] : []),
    { id: 'search', label: t('chat.search.open'), icon: SearchIcon, onSelect: onSearch },
    { id: 'details', label: t('chat.details'), icon: InfoIcon, onSelect: () => onOpenPanel('details') },
    { id: 'settings', label: t('chat.settings'), icon: SettingsIcon, onSelect: () => onOpenPanel('settings') },
  ]
  return (
    <header className="flex h-toolbar shrink-0 items-center gap-2 border-b border-border px-4 max-lg:px-2">
      {narrow ? <IconLink href="/chat" icon={ArrowLeftIcon} label={t('chat.backToList')} /> : null}
      {direct || room.avatar ? <Avatar name={room.name} size={24} src={room.avatar ? mediaPath(room.avatar) : null} /> : <Icon icon={HashIcon} size={18} className="text-subtle" />}
      <h2 className="min-w-0 truncate text-md font-semibold">{room.name}</h2>
      <EncryptionMark encrypted={room.encrypted} t={t} label={!narrow} />
      {!direct && !narrow && !bare ? <span className="shrink-0 text-sm text-muted-foreground">{t.plural('chat.members.count', members)}</span> : null}
      <span className="flex-1" />
      {bare ? null : <HeaderActions room={room} t={t} narrow={narrow} calls={calls} inCall={inCall} detailsOpen={detailsOpen} entries={entries} onToggleDetails={onToggleDetails} onSearch={onSearch} onCall={onCall} />}
    </header>
  )
}

function HeaderActions({ room, t, narrow, calls, inCall, detailsOpen, entries, onToggleDetails, onSearch, onCall }: Pick<Props, 'room' | 't' | 'narrow' | 'calls' | 'inCall' | 'detailsOpen' | 'onToggleDetails' | 'onSearch' | 'onCall'> & { entries: MenuEntry[] }) {
  return (
    <>
      {room.call.active && !inCall && room.call.available ? (
        <Button variant="filled" compact icon={VideoIcon} onClick={() => onCall(true)}>
          {narrow ? null : t('chat.call.active')}
        </Button>
      ) : null}
      {narrow ? (
        <Menu align="end" trigger={<IconButton icon={MoreHorizontalIcon} label={t('chat.menu')} />} entries={entries} />
      ) : (
        <>
          {room.call.available ? (
            <>
              <IconButton icon={PhoneIcon} label={t('chat.call.audio')} disabled={inCall} onClick={() => onCall(false)} />
              <IconButton icon={VideoIcon} label={t('chat.call.video')} disabled={inCall} onClick={() => onCall(true)} />
            </>
          ) : !calls ? (
            <IconButton icon={PhoneOffIcon} label={t('chat.calls.off')} aria-disabled onClick={() => notify(t('chat.calls.off'))} />
          ) : null}
          <IconButton icon={SearchIcon} label={t('chat.search.open')} onClick={onSearch} />
          <IconButton icon={InfoIcon} label={t('chat.details')} aria-pressed={detailsOpen} className={detailsOpen ? 'bg-accent' : undefined} onClick={onToggleDetails} />
        </>
      )}
    </>
  )
}
