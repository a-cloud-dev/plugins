import { AppHeader, Empty, Tabs, useT, useVisit } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { addressOf } from '../shared/filter.ts'
import { Frame } from '../shared/Frame.tsx'
import { PageRows } from '../shared/PageRows.tsx'
import { turning, type Part } from '../shared/part.ts'
import type { FrameData, Recent } from '../shared/types.ts'

export type MineData = { frame: FrameData; show: string; pages: Recent[]; part: Part | null }

const KINDS = ['visited', 'created', 'drafts', 'starred']
const address = (show: string) => (show === 'visited' ? '/mine' : `/mine?show=${show}`)

export function Mine({ frame, show, pages, part }: MineData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const turn = (page: string) => void visit('get', addressOf('/mine', { show, page }))
  return (
    <Frame title={t('nav.mine')} frame={frame} at="mine" act={act}>
      <AppHeader title={t('nav.mine')}>
        <Tabs label={t('nav.mine')} active={show} items={KINDS.map((id) => ({ id, label: t(`mine.${id}`), to: address(id) }))} />
      </AppHeader>
      {pages.length === 0 ? <Empty icon="note" title={t(`mine.${show}.empty`)} /> : <PageRows label={t(`mine.${show}`)} pages={pages} edit={show === 'drafts'} turning={turning(part, turn)} />}
    </Frame>
  )
}
