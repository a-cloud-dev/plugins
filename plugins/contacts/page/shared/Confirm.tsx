import { Button, Dialog, Row, useT } from '@a-cloud/ui'

type Props = { question: string; action: string; busy?: boolean; onConfirm: () => void; onCancel: () => void }

export function Confirm({ question, action, busy, onConfirm, onCancel }: Props) {
  const t = useT()
  const end = question.lastIndexOf('? ') + 1
  const [title, description] = end === 0 ? [question, undefined] : [question.slice(0, end), question.slice(end + 1)]
  return (
    <Dialog title={title} description={description} open onClose={onCancel}>
      <Row gap={2}>
        <Button onPress={onCancel}>{t('cancel')}</Button>
        <Button variant="danger" disabled={busy} onPress={onConfirm}>
          {action}
        </Button>
      </Row>
    </Dialog>
  )
}
