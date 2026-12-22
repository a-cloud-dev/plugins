import { Suspense, lazy } from 'react'
import { usePage } from '@inertiajs/react'
import { useCompanionTab } from './companionState'

const CompanionContent = lazy(() => import('./CompanionContent').then((m) => ({ default: m.CompanionContent })))

export function CompanionRail() {
  const { me, aiEnabled } = usePage().props
  const tab = useCompanionTab()
  if (!me || tab === null) return null
  return (
    <Suspense fallback={null}>
      <CompanionContent tab={tab} userId={me.id} aiEnabled={aiEnabled === true} />
    </Suspense>
  )
}
