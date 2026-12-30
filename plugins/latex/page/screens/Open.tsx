import { AppHeader, Button, Empty, Page, Toast, useState, useT, useVisit } from '@a-cloud/ui'
import { get, post, type Open as Props } from '../generated.ts'

export function Open({ file = '', name = '' }: Partial<Props>) {
  const t = useT()
  const visit = useVisit()
  const [wrong, setWrong] = useState('')
  const begin = async () => {
    const found = Object.values(await visit('post', post('/projects/from-files'), { file }))[0]
    if (found !== undefined) setWrong(found.startsWith('failed') ? t('refused') : found)
  }
  return (
    <Page title={name} nav="none">
      <AppHeader title={name} back={t('all')} onBack={() => void visit('get', get('/'))} />
      <Empty title={t('open.title')} body={t('open.about')} icon="file">
        <Button variant="filled" onPress={() => void begin()}>{t('open.begin')}</Button>
      </Empty>
      {wrong ? <Toast key={wrong} message={wrong} /> : null}
    </Page>
  )
}
