import { Button, Callout, List } from '@a-cloud/ui'
import { useEnv, useTaskState } from '@/state/env'

export function TaskLoading() {
  const { t, tasks: store } = useEnv()
  const { tasks, loading } = useTaskState(store)
  if (loading === 'loading' && tasks.length === 0) return <List loading label={t('cal.loading')} />
  if (loading !== 'failed') return null
  return (
    <Callout tone="danger" title={t('cal.tasks.failed')}>
      <Button onPress={() => void store.load()}>{t('cal.load.retry')}</Button>
    </Callout>
  )
}
