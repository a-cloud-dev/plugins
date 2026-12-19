import { Suspense, lazy, type ComponentProps } from 'react'
import { Skeleton } from '@/ui/Skeleton'

const Panel = lazy(() => import('./IssuePanel').then((module) => ({ default: module.IssuePanel })))

export function IssuePanel(props: ComponentProps<typeof Panel>) {
  return (
    <Suspense fallback={<Skeleton rows={1} className="m-6" />}>
      <Panel {...props} />
    </Suspense>
  )
}
