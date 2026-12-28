import { Dialog, IconButton, Row, Text, useT } from '@a-cloud/ui'

const MOST = 2000

export function Copying({ text, onClose }: { text: string | null; onClose: () => void }) {
  const t = useT()
  if (text === null) return null
  return (
    <Dialog title={t('message.copyHere')} open onClose={onClose}>
      <Row gap={2}>
        <Text>{text.length > MOST ? `${text.slice(0, MOST)} …` : text}</Text>
        <IconButton icon="copy" label={t('message.copyHere')} copy={text.slice(0, MOST)} />
      </Row>
    </Dialog>
  )
}
