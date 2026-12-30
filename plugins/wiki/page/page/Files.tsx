import { Attachments as Files, Dialog, DropArea, Section, useFormat, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import type { Attachment, OlderFile, PageInfo } from '../shared/types.ts'

const VERSIONS = 'versions'
const MOST = 200

export const attach = (act: Act, page: number, files: readonly { id: string }[], done: string) => void act.run('post', `/pages/${page}/attachments`, {}, { files: files.map((file) => file.id), done })

export function Attachments({ page, attachments, canEdit, act }: { page: PageInfo; attachments: Attachment[]; canEdit: boolean; act: Act }) {
  const t = useT()
  const { fill, when } = useFormat()
  const [opened, setOpened] = useState<number | null>(null)
  const looked = attachments.find((one) => one.id === opened)
  const shown = (file: OlderFile, name: string, { media_type, picture }: Attachment) => {
    const held = `file-${file.id}`
    return { id: String(file.id), name, size: file.size, type: media_type, note: `${file.person.name} · ${when(file.created_at)}`, file: held, ...(picture ? { picture: held } : {}) }
  }
  const versions = looked ? [looked, ...looked.older].map((file, at) => shown(file, fill('attach.version', { n: looked.older.length + 1 - at }), looked)) : []
  const remove = async (id: string) => {
    if (await act.run('delete', `/attachments/${id}`)) act.offer(t('attach.gone'), () => act.run('put', `/attachments/${id}/restore`))
  }
  const removing = canEdit ? { onRemove: (id: string) => void remove(id) } : {}
  return (
    <>
      {canEdit ? <DropArea label={t('attach.drop')} onDrop={(files) => attach(act, page.id, files, t('attach.done'))} /> : null}
      {attachments.length === 0 ? null : (
        <Section title={fill('attach.count', { n: attachments.length })}>
          <Files
            label={t('attach')}
            as="rows"
            files={attachments.slice(0, MOST).map((one) => shown(one, one.name, one))}
            menu={attachments.some((one) => one.older.length > 0) ? [{ id: VERSIONS, icon: 'clock', label: t('attach.versions') }] : undefined}
            onChoose={({ file }) => setOpened(Number(file))}
            {...removing}
          />
        </Section>
      )}
      {looked ? (
        <Dialog title={looked.name} open onClose={() => setOpened(null)}>
          <Files label={t('attach.versions')} as="rows" files={versions} {...removing} />
        </Dialog>
      ) : null}
    </>
  )
}
