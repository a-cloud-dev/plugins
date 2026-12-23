import { AppHeader, FileLink, Row, Section, Text, useT } from '@a-cloud/ui'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { count, fill } from '../shared/format.ts'
import type { FrameData } from '../shared/types.ts'

export type ExportedData = { frame: FrameData; count: number; format: string }

export function Exported({ frame, count: written, format }: ExportedData) {
  const t = useT()
  const act = useAct()
  return (
    <Frame title={t('export')} frame={frame} at="exchange" act={act} here="/exchange" readable>
      <AppHeader title={t('export')} />
      <Section title={fill(t(written === 1 ? 'export.done.one' : 'export.done'), { n: count(t, written) })} hint={t(`format.${format || 'vcard'}`)}>
        <Row>
          <FileLink label={t('export.download')} file="export" />
        </Row>
        <Text tone="muted">{t('export.fresh')}</Text>
      </Section>
    </Frame>
  )
}
