import { Dialog, TextField, useState, useT } from '@a-cloud/ui'

type Props = { title: string; label: string; initial?: string; busy: boolean; taken?: string[]; onSave: (name: string) => void; onClose: () => void }

export function NameDialog({ title, label, initial = '', busy, taken = [], onSave, onClose }: Props) {
  const t = useT()
  const [name, setName] = useState(initial)
  const wanted = name.trim()
  const isTaken = wanted !== initial && taken.some((one) => one.toLowerCase() === wanted.toLowerCase())
  return (
    <Dialog title={title} open confirm={{ label: t('save'), disabled: busy || isTaken || wanted === '' }} onConfirm={() => (wanted === initial ? onClose() : onSave(wanted))} onClose={onClose}>
      <TextField label={label} autoFocus value={name} error={isTaken ? t('label.exists') : undefined} onChange={setName} />
    </Dialog>
  )
}
