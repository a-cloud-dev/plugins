import { Button, Dialog, FileLink, Row, Text, useT, useVisit } from '@a-cloud/ui'
import { post, type Shown } from '../generated.ts'

type Props = { project: string; entry: Shown | undefined; mayWrite: boolean; onClose: () => void; tell: (words: string) => void }

export function Linked({ project, entry, mayWrite, onClose, tell }: Props) {
  const t = useT()
  const visit = useVisit()
  if (!entry) return null
  const name = entry.path.slice(entry.path.lastIndexOf('/') + 1)
  const own = async () => {
    const wrong = Object.values(await visit('post', post(`/projects/${project}/entries/${entry.id}/own`), {}, { only: ['entries', 'title', 'main'] }))[0]
    onClose()
    if (wrong !== undefined) tell(wrong.startsWith('failed') ? t('refused') : wrong)
  }
  return (
    <Dialog title={name} open onClose={onClose}>
      <Text>{t(entry.linked == null ? 'linked.hidden' : 'linked.about')}</Text>
      {entry.called == null || entry.called === name ? null : <Text>{t('linked.called').replace('{name}', entry.called)}</Text>}
      {entry.linked == null ? null : (
        <Row>
          <FileLink label={t('linked.open')} node={Number(entry.linked)} name={name} variant="filled" />
          {mayWrite ? <Button onPress={() => void own()}>{t('linked.own')}</Button> : null}
        </Row>
      )}
    </Dialog>
  )
}
