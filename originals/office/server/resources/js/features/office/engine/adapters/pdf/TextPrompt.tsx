import { useState } from 'react'
import { useT } from '@/i18n'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'

type Props = { title: string; label: string; onSubmit: (text: string) => void; onCancel: () => void }

export function TextPrompt({ title, label, onSubmit, onCancel }: Props) {
  const t = useT()
  const [text, setText] = useState('')
  const submit = () => onSubmit(text.trim())
  return (
    <Dialog
      open
      onOpenChange={(open) => !open && onCancel()}
      title={title}
      width={420}
      actions={
        <DialogActions>
          <Button variant="text" onClick={onCancel}>{t('common.cancel')}</Button>
          <Button variant="filled" onClick={submit}>{t('common.ok')}</Button>
        </DialogActions>
      }
    >
      <form onSubmit={(event) => { event.preventDefault(); submit() }}>
        <TextField label={label} value={text} autoFocus onChange={(event) => setText(event.target.value)} />
      </form>
    </Dialog>
  )
}
