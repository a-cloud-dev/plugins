import { Empty, useT } from '@a-cloud/ui'
import type { Activity as Data } from '../generated.ts'
import { useAct } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import { Hits } from '../shared/Hits.tsx'

export function Activity({ frame, hits }: Data) {
  const t = useT()
  const act = useAct()
  return (
    <Frame title={t('nav.activity')} frame={frame} at="activity" act={act}>
      {hits.length === 0 ? <Empty icon="bell" title={t('activity.empty')} body={t('activity.about')} /> : <Hits hits={hits} label={t('nav.activity')} />}
    </Frame>
  )
}
