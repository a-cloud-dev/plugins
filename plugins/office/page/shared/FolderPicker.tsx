import { FilePicker, Toast, useState, useT } from '@a-cloud/ui'

export function FolderPicker({ open, onClose, onChoose }: { open: boolean; onClose: () => void; onChoose: (folder: string) => void }) {
  const t = useT()
  const [refused, setRefused] = useState(0)
  const close = () => {
    setRefused(0)
    onClose()
  }
  const choose = ({ id, write }: { id: number; write?: boolean }) => {
    if (!write) return setRefused(refused + 1)
    setRefused(0)
    onChoose(String(id))
  }
  return (
    <>
      <FilePicker key={refused} label={t('folder')} kind="folder" write="needed" open={open} onClose={close} onChoose={choose} />
      {open && refused > 0 ? <Toast key={refused} message={t('folder.read')} /> : null}
    </>
  )
}
