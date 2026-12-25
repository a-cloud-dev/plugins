import { Button, Callout, Empty, Row, useT } from '@a-cloud/ui'
import { placePath } from '../shared/paths.ts'
import { useGoing } from '../shared/visit.ts'

export function NoAddress({ hasMail }: { hasMail: boolean }) {
  const t = useT()
  const visit = useGoing()
  const again = <Button onPress={() => void visit('get', placePath('inbox'))}>{t('address.again')}</Button>
  if (hasMail) return <Callout tone="warning" title={`${t('address.none')} ${t('address.none.body')}`}><Row gap={2}>{again}</Row></Callout>
  return <Empty title={t('address.none')} body={t('address.none.body')} icon="lock"><Row gap={2}>{again}</Row></Empty>
}
