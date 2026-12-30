import { FilePicker, List, ListItem, useCall, useState } from '@a-cloud/ui'
import type { Link } from '@/engine/model'
import { notify, notifyError } from '@/host/notices'
import { useEnv } from '@/state/env'
import { fileId, fileKey, filesOf } from '@/ui/links'
import { useRows, type Rows } from './useRows.ts'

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

type RowProps = { link: Link; rows: Rows; saving: (link: Link) => void } & Pick<Props, 'onOpen' | 'onRemove'>

function signOf(name: string): 'pdf' | 'picture' | 'spreadsheet' | 'presentation' | 'document' | 'file' {
  const end = name.slice(name.lastIndexOf('.') + 1).toLowerCase()
  if (end === 'pdf') return 'pdf'
  if (['png', 'jpg', 'jpeg', 'gif', 'webp', 'svg', 'heic'].includes(end)) return 'picture'
  if (['xlsx', 'xls', 'ods', 'csv'].includes(end)) return 'spreadsheet'
  if (['pptx', 'ppt', 'odp'].includes(end)) return 'presentation'
  return ['docx', 'doc', 'odt'].includes(end) ? 'document' : 'file'
}

function Row({ link, rows, saving, onOpen, onRemove }: RowProps) {
  const { t } = useEnv()
  const id = fileId(link.href)
  const name = rows.names.get(id ?? '') ?? link.title
  const isHidden = id !== null && name === ''
  const title = (name || t(isHidden ? 'cal.files.hidden' : 'cal.files')).slice(0, 500)
  const remove = onRemove ? [{ id: 'remove', icon: 'close' as const, label: t('cal.files.remove', { name: title }) }] : []
  const save = id === null ? [{ id: 'save', icon: 'download' as const, label: t('cal.files.save') }] : []
  const address = id !== null && !isHidden && rows.address.startsWith('https://') ? `${rows.address}/files/search?q=${encodeURIComponent(title)}&open=${id}` : null
  return (
    <ListItem
      title={title}
      oneLine
      leading={[{ kind: 'sign', icon: signOf(title) }]}
      {...(id === null ? { onPress: () => onOpen(link) } : {})}
      {...(id !== null && !isHidden ? { trailing: [{ kind: 'place' as const, file: id }] } : {})}
      {...(address ? { to: address } : {})}
      actions={[...save, ...remove]}
      onAction={(action) => (action === 'save' ? saving(link) : onRemove?.(link))}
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
        {files.map((link) => <Row key={link.href} link={link} rows={rows} saving={saving.start} onOpen={onOpen} {...(onRemove ? { onRemove } : {})} />)}
      </List>
      {saving.picker}
    </>
  )
}
