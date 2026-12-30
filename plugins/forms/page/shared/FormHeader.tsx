import { AppHeader, Tabs, useT } from '@a-cloud/ui'
import type { Shown } from './node.ts'
import type { FrameData } from './types.ts'

export type Tab = 'questions' | 'answers' | 'settings'

export function FormHeader({ frame, tab, children }: { frame: FrameData; tab: Tab; children?: Shown }) {
  const t = useT()
  const base = `/forms/${frame.id}`
  const items = [
    { id: 'questions', label: t('tab.questions'), to: base },
    ...(frame.answers ? [{ id: 'answers', label: t('tab.answers'), to: `${base}/answers` }] : []),
    ...(frame.edit ? [{ id: 'settings', label: t('tab.settings'), to: `${base}/settings` }] : []),
  ]
  return (
    <AppHeader title={frame.title || t('form.untitled')}>
      {children}
      {items.length > 1 ? <Tabs label={t('tabs')} active={tab} items={items} /> : null}
    </AppHeader>
  )
}
