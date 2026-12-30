import { Button, Dialog, IconButton, Row, Stack, Text, useT } from '@a-cloud/ui'

export function Apart({ id, onClose }: { id: string; onClose: () => void }) {
  const t = useT()
  const pages = `/projects/${id}?pages=true`
  return (
    <Dialog title={t('bar.pages')} open onClose={onClose}>
      <Stack gap={3}>
        <Text>{t('apart.how')}</Text>
        <Row gap={2}>
          <Button to={pages} variant="outlined">{t('apart.open')}</Button>
          <IconButton icon="link" label={t('apart.copy')} copy={pages} />
        </Row>
      </Stack>
    </Dialog>
  )
}
