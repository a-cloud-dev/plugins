import { Button, Dialog, Row, useT } from '@a-cloud/ui'

type Props = { title: string; why?: string; yes?: string; onYes: () => void; onClose: () => void }

export function Confirm({ title, why, yes, onYes, onClose }: Props) {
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
          {yes ?? t('remove')}
        </Button>
      </Row>
    </Dialog>
  )
}
