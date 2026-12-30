import { FileLink, FilePicker, List, ListItem, useCall, useState } from '@a-cloud/ui'
import type { Link } from '@/engine/model'
import { notify, notifyError } from '@/host/notices'
import { useEnv } from '@/state/env'
import { fileId, fileKey, filesOf } from '@/ui/links'
import { useRows, type FileRow } from './useRows.ts'

type Props = { links: readonly Link[]; event: string | null; onOpen: (copy: Link) => void; onRemove?: (link: Link) => void }

function useSaving(event: string | null) {
  const { t, prefs } = useEnv()
  const call = useCall()
  const [waiting, setWaiting] = useState<Link | null>(null)
  const save = async (link: Link) => {
    const { errors } = await call('post', '/files/save', { key: fileKey(link.href) ?? '', event })
    if (Object.keys(errors).length > 0) notifyError(t('cal.toast.failed'))
    else notify(t('cal.files.saved', { name: link.title }))
  }
  const chosen = async (folder: string) => {
    const link = waiting
    setWaiting(null)
    try {
      await prefs.update({ fileFolder: folder })
    } catch {
      notifyError(t('cal.toast.failed'))
      return
    }
    if (link) await save(link)
  }
  return {
    start: (link: Link) => (prefs.fileFolder ? void save(link) : setWaiting(link)),
    picker: <FilePicker label={t('cal.attach.folder.choose')} kind="folder" write="needed" open={waiting !== null} onClose={() => setWaiting(null)} onChoose={({ id }) => void chosen(String(id))} />,
  }
}

type RowProps = { link: Link; row: FileRow | undefined; saving: (link: Link) => void } & Pick<Props, 'onOpen' | 'onRemove'>

function Row({ link, row, saving, onOpen, onRemove }: RowProps) {
  const { t } = useEnv()
  const id = fileId(link.href)
  const title = (row?.name ?? (link.title || t('cal.files'))).slice(0, 500)
  const remove = onRemove ? [{ id: 'remove', icon: 'close' as const, label: t('cal.files.remove', { name: link.title }) }] : []
  const save = id === null ? [{ id: 'save', icon: 'folder' as const, label: t('cal.files.save') }] : []
  return (
    <ListItem
      title={title}
      oneLine
      leading={row && id !== null ? [{ kind: 'preview', file: id, version: row.version, name: title.slice(0, 100) }] : [{ kind: 'sign', icon: 'paperclip' }]}
      {...(id !== null ? { trailing: [{ kind: 'place' as const, file: id }] } : {})}
      {...(id === null ? { onPress: () => onOpen(link) } : {})}
      actions={[...save, ...remove]}
      onAction={(action) => (action === 'save' ? saving(link) : onRemove?.(link))}
      {...(id !== null ? { below: <FileLink label={t('cal.files.open')} node={Number(id)} name={title} /> } : {})}
    />
  )
}

export function FileRows({ links, event, onOpen, onRemove }: Props) {
  const { t } = useEnv()
  const files = filesOf(links)
  const rows = useRows(files.flatMap(({ href }) => fileId(href) ?? []))
  const saving = useSaving(event)
  if (files.length === 0) return null
  return (
    <>
      <List label={t('cal.files')}>
        {files.map((link) => <Row key={link.href} link={link} row={rows.get(fileId(link.href) ?? '')} saving={saving.start} onOpen={onOpen} {...(onRemove ? { onRemove } : {})} />)}
      </List>
      {saving.picker}
    </>
  )
}
