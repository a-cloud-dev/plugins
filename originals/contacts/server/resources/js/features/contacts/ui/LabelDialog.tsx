import { useState } from 'react'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { useContactsT } from '../messages'

type Props = { open: boolean; title: string; fieldLabel?: string; initial: string; confirm: string; taken: readonly string[]; onClose: () => void; onSubmit: (name: string) => void }

export function LabelDialog({ open, title, fieldLabel, initial, confirm, taken, onClose, onSubmit }: Props) {
  const t = useContactsT()
  const [typed, setTyped] = useState<string | null>(null)
  const name = (typed ?? initial).trim()
  const clash = name !== initial && taken.some((entry) => entry.toLowerCase() === name.toLowerCase())
  const valid = name !== '' && !clash && !name.includes(',')
  const submit = () => {
    if (!valid) return
    onSubmit(name)
    setTyped(null)
  }
  const close = () => {
    setTyped(null)
    onClose()
  }
  return (
    <Dialog open={open} onOpenChange={(next) => (next ? undefined : close())} title={title} width={400}>
      <form
        onSubmit={(event) => {
          event.preventDefault()
          submit()
        }}
      >
        <TextField label={fieldLabel ?? t('con.label.name')} value={typed ?? initial} autoFocus error={clash ? t('con.label.taken') : null} onChange={(event) => setTyped(event.target.value)} />
        <DialogActions>
          <Button variant="text" onClick={close}>{t('con.cancel')}</Button>
          <Button variant="filled" type="submit" disabled={!valid}>{confirm}</Button>
        </DialogActions>
      </form>
    </Dialog>
  )
}
