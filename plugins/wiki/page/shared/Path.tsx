import { Crumbs, useT } from '@a-cloud/ui'
import type { FrameData } from './types.ts'

export const headOf = (frame: FrameData): string => (frame.crumbs[0]?.label ?? '').slice(0, 120)

export function Path({ frame }: { frame: FrameData }) {
  const t = useT()
  const [space, ...above] = frame.crumbs
  const steps = above.filter((crumb) => crumb.path !== space?.path)
  const blog = frame.post && frame.space ? [{ label: t('blog'), to: `/spaces/${frame.space.key}/blog` }] : []
  const items = [...blog, ...steps.map((crumb) => ({ label: crumb.label, to: crumb.path }))]
  return items.length === 0 ? null : <Crumbs label={t('page.above')} items={items} />
}
