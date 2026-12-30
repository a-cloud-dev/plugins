import { Button, Empty, Page, useState, useT } from '@a-cloud/ui'
import { NewChart } from '../shared/Frame.tsx'
import type { Start as StartData } from '../shared/types.ts'

export function Start({ is_administrator }: StartData) {
  const t = useT()
  const [isNew, setNew] = useState(false)
  return (
    <Page title={t('app')} nav="none">
      <Empty icon="people" title={t(is_administrator ? 'start.title' : 'start.nothing')} body={t(is_administrator ? 'start.body' : 'start.ask')}>
        {is_administrator ? (
          <Button variant="filled" onPress={() => setNew(true)}>
            {t('chart.new')}
          </Button>
        ) : null}
      </Empty>
      {isNew ? <NewChart onClose={() => setNew(false)} /> : null}
    </Page>
  )
}
