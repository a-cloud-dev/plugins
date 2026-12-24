import { AppHeader, Button, Empty, Row, Tabs, useT, useVisit } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import { PageRows } from '../shared/PageRows.tsx'
import type { FrameData, Recent } from '../shared/types.ts'

export type MineData = { frame: FrameData; show: string; pages: Recent[]; more: boolean }

const KINDS = ['visited', 'created', 'drafts', 'starred']
const address = (show: string) => (show === 'visited' ? '/mine' : `/mine?show=${show}`)

export function Mine({ frame, show, pages, more }: MineData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const showMore = () => void visit('get', `/mine?show=${show}&most=${pages.length + 50}`)
  return (
    <Frame title={t('nav.mine')} frame={frame} at="mine" act={act}>
      <AppHeader title={t('nav.mine')}>
        <Tabs label={t('nav.mine')} active={show} items={KINDS.map((id) => ({ id, label: t(`mine.${id}`), to: address(id) }))} />
      </AppHeader>
      {pages.length === 0 ? <Empty icon="note" title={t(`mine.${show}.empty`)} /> : <PageRows label={t(`mine.${show}`)} pages={pages} edit={show === 'drafts'} />}
      {more ? (
        <Row gap={2}>
          <Button onPress={showMore}>{t('search.more')}</Button>
        </Row>
      ) : null}
    </Frame>
  )
}
