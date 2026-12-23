import { Button, Dialog, Row, useT } from '@a-cloud/ui'

type Props = { title: string; why?: string; onYes: () => void; onClose: () => void }

export function Confirm({ title, why, onYes, onClose }: Props) {
  const t = useT()
  return (
    <Dialog title={title} description={why} open onClose={onClose}>
      <Row gap={2} align="end">
        <Button variant="text" onPress={onClose}>{t('cancel')}</Button>
        <Button
          variant="danger"
          onPress={() => {
            onClose()
            onYes()
          }}
        >
          {t('remove')}
        </Button>
      </Row>
    </Dialog>
  )
}
