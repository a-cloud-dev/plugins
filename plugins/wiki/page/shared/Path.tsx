import { Row, Tag } from '@a-cloud/ui'
import type { FrameData } from './types.ts'

const LAST = 4

export const headOf = (frame: FrameData): string => (frame.crumbs[0]?.label ?? '').slice(0, 120)

export function Path({ frame }: { frame: FrameData }) {
  const [space, ...above] = frame.crumbs
  const steps = above.filter((crumb) => crumb.path !== space?.path).slice(-LAST)
  if (steps.length === 0) return null
  return (
    <Row gap={1} wrap>
      {steps.map((crumb) => (
        <Tag key={crumb.path} label={crumb.label.slice(0, 40)} to={crumb.path} />
      ))}
    </Row>
  )
}
