import { useRef, useState } from 'react'
import { useT } from '@/i18n'
import { sendAttachment } from '@/http/attach'
import { Button, IconButton } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { FilePicker } from '@/ui/FilePicker'
import { Icon } from '@/ui/Icon'
import { notifyError } from '@/ui/hooks/snackbar'
import { useAsyncResult } from '@/ui/hooks/useAsyncResult'
import { call } from '@/http/client'
import type { WikiAttachment } from '@/types/api'
import { wikiApi } from '../data/api'
import { FileIcon, PaperclipIcon, Trash2Icon } from 'lucide-react'

const NONE: WikiAttachment[] = []
const FAILED = 'failed'

function sizeText(bytes: number): string {
  return bytes < 1024 * 1024 ? `${Math.max(1, Math.round(bytes / 1024))} KB` : `${(bytes / 1024 / 1024).toFixed(1)} MB`
}

export function Attachments({ pageId, editable }: { pageId: number; editable: boolean }) {
  const t = useT()
  const picker = useRef<HTMLInputElement>(null)
  const [round, setRound] = useState(0)
  const [preview, setPreview] = useState<WikiAttachment | null>(null)
  const loaded = useAsyncResult<WikiAttachment[] | typeof FAILED>(`${pageId}:${round}`, () => wikiApi.attachments(pageId).catch(() => FAILED), NONE, 0)
  const files = loaded === FAILED ? NONE : loaded
  const refresh = () => setRound(round + 1)
  const upload = (list: FileList) => {
    const file = list[0]
    if (file) sendAttachment(file, pageId).then(refresh, () => notifyError(t('wiki.attach.failed')))
  }
  const remove = (id: number) => call<void>('delete', `/wiki/attachments/${id}`).then(refresh, () => notifyError(t('wiki.attach.failed')))
  if (files.length === 0 && !editable) return null
  return (
    <section aria-label={t('wiki.attach')} className="print:hidden">
      <div className="mb-1 flex min-h-control items-center gap-2">
        <h2 className="flex-1 text-sm font-medium text-muted-foreground">{t('wiki.attach')}</h2>
        {editable ? (
          <>
            <FilePicker ref={picker} onFiles={upload} />
            <Button variant="text" compact icon={PaperclipIcon} onClick={() => picker.current?.click()}>
              {t('wiki.attach.add')}
            </Button>
          </>
        ) : null}
      </div>
      {loaded === FAILED ? (
        <p role="alert" className="py-2 text-sm text-destructive">
          {t('wiki.load.failed')}
        </p>
      ) : null}
      <ul className="m-0 list-none p-0">
        {files.map((file) => (
          <li key={file.id} className="flex min-h-row items-center gap-3 border-b border-border">
            {file.mime.startsWith('image/') ? (
              <Button variant="quiet" compact aria-label={file.name} className="size-8 shrink-0 overflow-hidden p-0" onClick={() => setPreview(file)}>
                <img src={file.url} alt="" className="size-8 object-cover" />
              </Button>
            ) : (
              <Icon icon={FileIcon} size={16} className="text-muted-foreground" />
            )}
            <a href={file.url} download={file.name} className="min-w-0 flex-1 truncate text-foreground no-underline hover:underline">
              {file.name}
            </a>
            <span className="text-xs text-muted-foreground">{sizeText(file.size)}</span>
            {editable ? <IconButton small icon={Trash2Icon} label={t('wiki.attach.delete')} onClick={() => void remove(file.id)} /> : null}
          </li>
        ))}
      </ul>
      {preview ? (
        <Dialog open onOpenChange={(open) => (open ? undefined : setPreview(null))} title={preview.name} width={900} closeLabel={t('wiki.close')} actions={<Button variant="outlined" href={preview.url} download>{t('wiki.attach.download')}</Button>}>
          <img src={preview.url} alt={preview.name} className="mx-auto max-h-96 max-w-full rounded-md object-contain" />
        </Dialog>
      ) : null}
    </section>
  )
}
