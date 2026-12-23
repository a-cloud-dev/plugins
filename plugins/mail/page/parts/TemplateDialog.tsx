import { Button, Dialog, Form, RichText, Row, TextField, useState, useT, type Doc } from '@a-cloud/ui'
import type { Teller } from '../shared/act.ts'

export type TemplateStart = { name: string; subject: string; body: Doc | null }
type Props = { start: TemplateStart; teller: Teller; onSave: (input: TemplateStart) => Promise<unknown>; onClose: () => void }

export function TemplateDialog({ start, teller, onSave, onClose }: Props) {
  const t = useT()
  const [name, setName] = useState(start.name.slice(0, 80))
  const [subject, setSubject] = useState(start.subject)
  const [body, setBody] = useState(start.body)
  const save = async () => {
    if (name.trim() !== '' && (await onSave({ name, subject, body })) !== null) onClose()
  }
  return (
    <Dialog title={t('template')} open onClose={onClose}>
      <Form onSubmit={() => void save()}>
        <TextField label={t('name')} value={name} maxLength={80} autoFocus onChange={setName} />
        <TextField label={t('subject')} value={subject} maxLength={500} onChange={setSubject} />
        <RichText label={t('message')} value={start.body} placeholder={t('message.write')} onChange={setBody} onSave={setBody} />
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" type="submit" disabled={name.trim() === '' || teller.busy}>{t('save')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
