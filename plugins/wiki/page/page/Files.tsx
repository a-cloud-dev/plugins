import { DropArea, FileField, List, ListItem, Section, Stack, Text, useRef, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { fill, size, when } from '../shared/format.ts'
import type { Attachment, OlderFile, PageInfo } from '../shared/types.ts'
import { useWrite } from '../shared/visits.ts'

type RowProps = { one: Attachment; canEdit: boolean; onRemove: (id: number) => void }

function FileRows({ one, canEdit, onRemove }: RowProps) {
  const t = useT()
  const [open, setOpen] = useState(false)
  const about = (file: Attachment | OlderFile) => [size(t, file.size), file.person.name, when(t, file.created_at)].join(' · ')
  const versions = { id: 'versions', icon: 'clock' as const, label: fill(t(open ? 'attach.versions.hide' : 'attach.versions'), { n: one.older.length }) }
  const remove = { id: 'remove', icon: 'trash' as const, danger: true, label: t('attach.delete') }
  const actions = [...(one.older.length > 0 ? [versions] : []), ...(canEdit ? [remove] : [])]
  return (
    <>
      <ListItem title={one.name} description={about(one)} file={`file-${one.id}`} leading={[{ kind: 'icon', icon: 'paperclip', label: t('attach') }]} actions={actions} onAction={(action) => (action === 'versions' ? setOpen(!open) : onRemove(one.id))} />
      {open
        ? one.older.map((file, at) => {
            const label = fill(t('attach.version'), { n: one.older.length - at })
            return (
              <ListItem
                key={file.id}
                title={label}
                description={about(file)}
                file={`file-${file.id}`}
                leading={[{ kind: 'icon', icon: 'clock', label: t('attach.old') }]}
                actions={canEdit ? [remove] : undefined}
                onAction={() => onRemove(file.id)}
              />
            )
          })
        : null}
    </>
  )
}

type Props = { page: PageInfo; attachments: Attachment[]; adding: boolean; canEdit: boolean; act: Act }

export function Attachments({ page, attachments, adding, canEdit, act }: Props) {
  const t = useT()
  const visit = useWrite()
  const [error, setError] = useState<string | undefined>()
  const sent = useRef(new Set<string>())
  const line = useRef<Promise<unknown>>(Promise.resolve())
  const send = async (files: string[]) => {
    const [failure] = Object.values(await visit('post', `/pages/${page.id}/attachments`, {}, { files }))
    setError(failure)
  }
  const attach = (files: readonly { id: string }[]) => {
    const fresh = files.map((file) => file.id).filter((id) => !sent.current.has(id))
    if (fresh.length === 0) return
    fresh.forEach((id) => sent.current.add(id))
    line.current = line.current.then(() => send(fresh))
  }
  const remove = (id: number) => void act.run('delete', `/attachments/${id}`, undefined, t('attach.gone'))
  const drop = canEdit ? <DropArea label={t('attach.drop')} onDrop={attach} /> : null
  if (attachments.length === 0 && !adding && error === undefined) return drop
  return (
    <Section title={fill(t('attach.count'), { n: attachments.length })}>
      <Stack gap={2}>
        {drop}
        {error !== undefined && !adding ? <Text tone="danger">{error}</Text> : null}
        {attachments.length > 0 ? (
          <List label={t('attach')}>
            {attachments.map((one) => (
              <FileRows key={one.id} one={one} canEdit={canEdit} onRemove={remove} />
            ))}
          </List>
        ) : null}
        {canEdit && adding ? <FileField label={t('attach.add')} multiple error={error} onChange={attach} /> : null}
      </Stack>
    </Section>
  )
}
