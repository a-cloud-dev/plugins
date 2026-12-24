import { Crumbs, useT } from '@a-cloud/ui'
import type { FrameData } from './types.ts'

export function Path({ frame }: { frame: FrameData }) {
  const t = useT()
  const [space, ...above] = frame.crumbs
  if (space === undefined) return null
  const steps = above.filter((crumb) => crumb.path !== space.path)
  const blog = frame.post && frame.space ? [{ label: t('blog'), to: `/spaces/${frame.space.key}/blog` }] : []
  return <Crumbs label={t('page.above')} items={[{ label: space.label, to: space.path }, ...blog, ...steps.map((crumb) => ({ label: crumb.label, to: crumb.path }))]} />
}
