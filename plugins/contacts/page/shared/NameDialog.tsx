import { Button, Dialog, Form, Row, Stack, TextField, useState, useT } from '@a-cloud/ui'

type Props = { title: string; label: string; initial?: string; busy: boolean; taken?: string[]; onSave: (name: string) => void; onClose: () => void }

export function NameDialog({ title, label, initial = '', busy, taken = [], onSave, onClose }: Props) {
  const t = useT()
  const [name, setName] = useState(initial)
  const [isTaken, setTaken] = useState(false)
  const wanted = name.trim()
  const save = () => {
    if (wanted === '' || wanted === initial) return onClose()
    if (taken.some((one) => one.toLowerCase() === wanted.toLowerCase())) return setTaken(true)
    onSave(wanted)
  }
  const type = (next: string) => {
    setTaken(false)
    setName(next)
  }
  return (
    <Dialog title={title} open onClose={onClose}>
      <Form onSubmit={save}>
        <Stack gap={3}>
          <TextField label={label} value={name} error={isTaken ? t('label.exists') : undefined} onChange={type} />
          <Row gap={2} align="end">
            <Button onPress={onClose}>{t('cancel')}</Button>
            <Button type="submit" variant="filled" disabled={busy || wanted === ''}>
              {t('save')}
            </Button>
          </Row>
        </Stack>
      </Form>
    </Dialog>
  )
}
