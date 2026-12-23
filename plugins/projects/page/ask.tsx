import { Button, Dialog, Form, Row, TextField, useState, type ComponentProps } from '@a-cloud/ui'
import { useText } from './model.ts'

type ButtonsProps = { label: string; disabled?: boolean; danger?: boolean; onYes?: () => void; onClose: () => void; children?: ComponentProps<'Row'>['children'] }

export function Buttons({ label, disabled = false, danger = false, onYes, onClose, children }: ButtonsProps) {
  const t = useText()
  return (
    <Row gap={2} align="end">
      {children}
      <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
      <Button variant={danger ? 'danger' : 'filled'} disabled={disabled} {...(onYes ? { onPress: onYes } : { type: 'submit' })}>{label}</Button>
    </Row>
  )
}

type AskNameProps = { title: string; label: string; start?: string | undefined; save?: string; most?: number; error?: string; onSave: (name: string) => void; onClose: () => void }

export function AskName({ title, label, start = '', save, most = 80, error = '', onSave, onClose }: AskNameProps) {
  const t = useText()
  const [name, setName] = useState(start)
  return (
    <Dialog title={title} open onClose={onClose}>
      <Form error={error} onSubmit={() => onSave(name.trim())}>
        <TextField label={label} required autoFocus maxLength={most} value={name} onChange={setName} />
        <Buttons label={save ?? t('prj.save')} disabled={name.trim() === ''} onClose={onClose} />
      </Form>
    </Dialog>
  )
}
