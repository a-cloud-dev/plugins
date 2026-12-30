import { Dialog, FileLink, Menu, useState, useT, useVisit } from '@a-cloud/ui'
import { remove, type Place } from '../generated.ts'
import type { Tell } from '../acting.ts'

export function FolderHead({ folder, tell }: { folder: Place; tell: Tell }) {
  const t = useT()
  const visit = useVisit()
  const [isLeaving, setLeaving] = useState(false)
  const leave = async () => {
    setLeaving(false)
    await visit('delete', remove(`/folders/${folder.id}`))
    tell(t('folder.removed'))
  }
  return (
    <>
      <FileLink node={Number(folder.folder)} name={folder.name} label={t('files.show')} />
      <Menu label={t('more')} icon="more" items={[{ id: 'remove', label: t('folder.remove'), icon: 'close' }]} onChoose={() => setLeaving(true)} />
      <Dialog title={folder.name} description={t('folder.leave')} open={isLeaving} confirm={{ label: t('folder.remove') }} onConfirm={() => void leave()} onClose={() => setLeaving(false)} />
    </>
  )
}
