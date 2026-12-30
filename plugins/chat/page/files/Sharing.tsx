import { Dialog, FileActions, Row, Stack, Text, useT } from '@a-cloud/ui'

export function Sharing({ files, onClose }: { files: { id: string; name: string }[]; onClose: () => void }) {
  const t = useT()
  return (
    <Dialog title={t('file.share')} description={t('file.shareAbout')} open onClose={onClose}>
      <Stack gap={2}>
        {files.map(({ id, name }) => <Row key={id} gap={2} wrap><Text>{name}</Text><FileActions node={id} actions={['share']} /></Row>)}
      </Stack>
    </Dialog>
  )
}
