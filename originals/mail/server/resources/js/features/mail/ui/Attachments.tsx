import { Suspense, useState } from 'react'
import type { MailAttachmentView, MailRef } from '@/types/api'
import { Viewer, viewerKind, type ViewerItem } from '@/features/viewer/light'
import { useFormat, useT } from '@/i18n'
import { Frame } from '@/ui/Box'
import { Button, IconButton } from '@/ui/Button'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import { mailApi } from '../data/mailApi'
import { useMailT } from '../messages'
import { DownloadIcon, EyeIcon, FolderInputIcon } from 'lucide-react'

export function attachmentUrl(ref: MailRef, attachment: MailAttachmentView, inline = false): string {
  return `/mail/messages/${ref.mailboxId}/${ref.uid}/attachments/${attachment.index}${inline ? '?inline=1' : ''}`
}

const RASTER = ['image/png', 'image/jpeg', 'image/gif', 'image/webp']

export function Attachments({ message, items }: { message: MailRef; items: MailAttachmentView[] }) {
  const format = useFormat()
  const t = useMailT()
  const shellT = useT()
  const [previewIndex, setPreviewIndex] = useState<number | null>(null)
  const save = async (item: MailAttachmentView) => {
    try {
      const saved = await mailApi.saveAttachment(message.mailboxId, message.uid, item.index)
      notify(t('mail.attachment.saved', { name: saved.name, folder: saved.folderName }))
    } catch {
      notifyError(t('mail.error.network'))
    }
  }
  if (items.length === 0) return null
  const pictures = items.filter((item) => RASTER.includes(item.contentType))
  const viewerItems: ViewerItem[] = items.map((item) => ({ id: item.index, name: item.name, mime: item.contentType, size: item.size }))
  const byIndex = (index: number) => items.find((item) => item.index === index)
  return (
    <div className="flex flex-col gap-2">
      {pictures.length > 0 ? (
        <div className="flex flex-wrap gap-2">
          {pictures.slice(0, 4).map((item) => (
            <Frame key={item.index} className="overflow-hidden">
              <Button variant="text" className="h-auto p-0" aria-label={`${shellT('shell.preview')}: ${item.name}`} onClick={() => setPreviewIndex(item.index)}>
                <img src={attachmentUrl(message, item, true)} alt={item.name} className="size-24 object-cover" loading="lazy" />
              </Button>
            </Frame>
          ))}
        </div>
      ) : null}
      <ul className="m-0 flex list-none flex-wrap gap-2 p-0">
        {items.map((item) => {
          const canPreview = viewerKind({ mime: item.contentType, name: item.name }) !== 'none'
          return (
            <li key={item.index} className="flex list-none items-center gap-0.5">
              <Button variant="outlined" compact href={attachmentUrl(message, item)} download icon={DownloadIcon}>
                <span className="max-w-60 truncate">{item.name}</span>
                <span className="text-xs text-subtle">{format.bytes(item.size)}</span>
              </Button>
              {canPreview ? (
                <IconButton small icon={EyeIcon} label={`${shellT('shell.preview')}: ${item.name}`} onClick={() => setPreviewIndex(item.index)} />
              ) : null}
              <IconButton small icon={FolderInputIcon} label={t('mail.attachment.save')} onClick={() => void save(item)} />
            </li>
          )
        })}
      </ul>
      {previewIndex !== null ? (
        <Suspense fallback={null}>
          <Viewer
            items={viewerItems}
            openId={previewIndex}
            contentUrl={(id) => {
              const target = byIndex(id)
              return target ? attachmentUrl(message, target, true) : ''
            }}
            downloadUrl={(id) => {
              const target = byIndex(id)
              return target ? attachmentUrl(message, target, false) : ''
            }}
            onNavigate={setPreviewIndex}
            onClose={() => setPreviewIndex(null)}
          />
        </Suspense>
      ) : null}
    </div>
  )
}
