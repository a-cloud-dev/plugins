import { AppHeader, FileLink, List, ListItem, Row, Section, Text, useT } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import type { FrameData } from '../shared/types.ts'

export type ExportData = { frame: FrameData; title: string; back: string; pages: number; markdown: string; html: string }

export function ExportFiles({ frame, title, back, pages, markdown, html }: ExportData) {
  const t = useT()
  const act = useAct()
  return (
    <Frame title={fill(t('export.title'), { title })} frame={frame} at="page" act={act}>
      <AppHeader title={fill(t('export.title'), { title })} />
      <Section title={t('export.ready')} hint={t('export.hint')}>
        <Text tone="muted">{fill(t(pages === 1 ? 'export.page' : 'export.pages'), { n: pages })}</Text>
        <Row gap={4} wrap>
          <FileLink label={t('export.html')} file={html} />
          <FileLink label={t('export.markdown')} file={markdown} />
        </Row>
      </Section>
      <List>
        <ListItem title={fill(t('export.back'), { title })} to={back} leading={[{ kind: 'icon', icon: 'note', label: t('page') }]} />
      </List>
    </Frame>
  )
}
