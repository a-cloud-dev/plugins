import { Button, Callout, Empty, Row, useT, useVisit } from '@a-cloud/ui'
import { placePath } from '../shared/paths.ts'

export function NoAddress({ hasMail }: { hasMail: boolean }) {
  const t = useT()
  const visit = useVisit()
  const again = <Button onPress={() => void visit('get', placePath('inbox'))}>{t('address.again')}</Button>
  if (hasMail) return <Callout tone="warning" title={`${t('address.none')} ${t('address.none.body')}`}><Row gap={2}>{again}</Row></Callout>
  return <Empty title={t('address.none')} body={t('address.none.body')} icon="lock"><Row gap={2}>{again}</Row></Empty>
}
