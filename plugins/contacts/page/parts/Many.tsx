import { Button, Form, Row, Text, TextField, useState, useT, useVisit } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { listPath } from '../shared/paths.ts'

export function Many({ act, label, book }: { act: Act; label: string; book: string }) {
  const t = useT()
  const visit = useVisit()
  const [text, setText] = useState('')
  const save = async () => {
    if (await act.quiet('post', '/many', { text, book, labels: label === '' ? [] : [label] })) await visit('get', listPath({ label }))
  }
  return (
    <Form label={t('many')} onSubmit={() => void save()}>
      <Text tone="muted">{t('many.hint')}</Text>
      <TextField label={t('many')} multiline autoFocus value={text} maxLength={20000} hint={t('many.example')} onChange={setText} />
      <Row gap={2}>
        <Button type="submit" variant="filled" disabled={act.busy || text.trim() === ''}>
          {t('create')}
        </Button>
      </Row>
    </Form>
  )
}
