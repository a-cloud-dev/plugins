import { Suspense, useState } from 'react'
import { EyeIcon, FileIcon, FolderOpenIcon, LockIcon, PhoneIcon } from 'lucide-react'
import type { ChatMedia, ChatMessage } from '@/types/api'
import { Viewer, viewerKind } from '@/features/viewer/light'
import { useT } from '@/i18n'
import { Frame, MediaFrame } from '@/ui/Box'
import { Button, IconButton } from '@/ui/Button'
import { Icon } from '@/ui/Icon'
import { ZoneGate } from '@/ui/ZoneGate'
import { Tag } from '@/ui/kit'
import { fileHref, fileRoleOf } from './model/files'
import { mediaPath, thumbnailPath } from './actions'
import { sizeText } from './clock'
import { bodyParts } from './model/mentions'
import { useMessageContext } from './context'

function Text({ body }: { body: string }) {
  const { members } = useMessageContext()
  const names = members.flatMap((member) => [member.name, member.username])
  return (
    <p className="text-base break-words whitespace-pre-wrap text-foreground">
      {bodyParts(body, names).map((part, index) =>
        part.href ? (
          <a key={index} href={part.href} target="_blank" rel="noopener noreferrer" className="text-primary underline underline-offset-2">
            {part.text}
          </a>
        ) : part.mention ? (
          <span key={index} className="rounded-sm bg-selected px-0.5 font-medium text-selected-foreground">
            {part.text}
          </span>
        ) : (
          <span key={index}>{part.text}</span>
        ),
      )}
    </p>
  )
}

export function Attachment({ media }: { media: ChatMedia }) {
  const { t } = useMessageContext()
  const shellT = useT()
  const [preview, setPreview] = useState(false)
  const canPreview = media.image || viewerKind({ mime: media.mime, name: media.name }) !== 'none'
  const viewerNode = preview ? (
    <Suspense fallback={null}>
      <Viewer
        items={[{ id: 1, name: media.name, mime: media.mime || (media.image ? 'image/png' : 'application/octet-stream'), size: media.size }]}
        openId={1}
        contentUrl={() => mediaPath(media.id)}
        downloadUrl={() => mediaPath(media.id)}
        onNavigate={() => undefined}
        onClose={() => setPreview(false)}
      />
    </Suspense>
  ) : null
  if (media.image) {
    return (
      <>
        <Button variant="text" className="h-auto w-fit max-w-full p-0" aria-label={`${shellT('shell.preview')}: ${media.name}`} onClick={() => setPreview(true)}>
          <MediaFrame src={thumbnailPath(media.id, 1024)} alt={media.name} loading="lazy" className="max-h-72 max-w-full object-contain" />
        </Button>
        {viewerNode}
      </>
    )
  }
  return (
    <>
      <div className="flex items-center gap-1">
        <Frame className="w-fit max-w-full overflow-hidden hover:bg-sidebar">
          <a href={mediaPath(media.id)} download={media.name} aria-label={`${t('chat.download')}: ${media.name}`} className="flex h-row items-center gap-2 px-3 text-sm no-underline">
            <Icon icon={FileIcon} size={16} />
            <span className="min-w-0 truncate font-medium">{media.name}</span>
            <span className="shrink-0 text-xs text-muted-foreground">{sizeText(media.size)}</span>
          </a>
        </Frame>
        {canPreview ? <IconButton small icon={EyeIcon} label={`${shellT('shell.preview')}: ${media.name}`} onClick={() => setPreview(true)} /> : null}
      </div>
      {viewerNode}
    </>
  )
}

function FileChip({ file }: { file: NonNullable<ChatMessage['file']> }) {
  const { t } = useMessageContext()
  const shellT = useT()
  return (
    <ZoneGate
      target="files"
      access={file.access}
      title={file.name}
      masked={file.masked}
      protectedLabel={shellT('zone.protectedItem')}
      zoneHint={(zone) => shellT('zone.onlyVia', { zone })}
      compact
    >
      <Frame className="w-fit max-w-full overflow-hidden hover:bg-sidebar">
        <a href={fileHref(file.id)} aria-label={`${t('chat.files.open')}: ${file.name}`} className="flex h-row items-center gap-2 px-3 text-sm no-underline">
          <Icon icon={FolderOpenIcon} size={16} />
          <span className="min-w-0 truncate font-medium">{file.name}</span>
          <Tag>{t(`chat.files.role.${fileRoleOf(file.role)}`)}</Tag>
        </a>
      </Frame>
    </ZoneGate>
  )
}

export function MessageBody({ message }: { message: ChatMessage }) {
  const { t } = useMessageContext()
  if (message.redacted) return <p className="text-base text-subtle italic">{t('chat.deleted')}</p>
  if (message.encrypted) {
    return (
      <p className="flex items-center gap-1.5 text-base text-subtle italic">
        <Icon icon={LockIcon} size={14} />
        {t('chat.encrypted')}
      </p>
    )
  }
  if (message.kind === 'call') {
    return (
      <p className="flex items-center gap-1.5 text-sm text-muted-foreground">
        <Icon icon={PhoneIcon} size={14} />
        {message.body}
      </p>
    )
  }
  if (message.file) return <FileChip file={message.file} />
  const text = message.kind === 'emote' ? `${message.senderName} ${message.body}` : message.body
  return (
    <div className="flex flex-col gap-1">
      {message.media ? <Attachment media={message.media} /> : null}
      {text !== '' && !(message.media && text === message.media.name) ? <Text body={text} /> : null}
    </div>
  )
}
