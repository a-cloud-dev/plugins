import { AppHeader, Callout, FileLink, List, ListItem, Row, Section, Text, ToggleChip, useT, useVisit } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { Archive } from '../shared/Archive.tsx'
import { fill } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import type { FrameData } from '../shared/types.ts'

export type ExportData = { frame: FrameData; above: number | null; title: string; back: string; pages: number; part: number; parts: number; markdown: string; html: string; word: string }

export function ExportFiles({ frame, above, title, back, pages, part, parts, markdown, html, word }: ExportData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  return (
    <Frame title={fill(t('export.title'), { title })} frame={frame} at="page" act={act} readable>
      <AppHeader title={fill(t('export.title'), { title })} />
      <Section title={t('export.ready')} hint={t('export.hint')}>
        <Text tone="muted">{fill(t(pages === 1 ? 'export.page' : 'export.pages'), { n: pages })}</Text>
        <Row gap={4} wrap>
          <FileLink label={t('export.word')} file={word} />
          <FileLink label={t('export.html')} file={html} />
          <FileLink label={t('export.markdown')} file={markdown} />
        </Row>
        {parts > 1 ? (
          <Callout tone="warning" title={fill(t('export.parts'), { part, parts })}>
            <Row gap={2} wrap>
              {Array.from({ length: Math.min(parts, 50) }, (_, at) => at + 1).map((one) => (
                <ToggleChip key={one} label={fill(t('export.part'), { n: one })} pressed={one === part} onChange={() => void visit('get', `${back}/export/${one}`)} />
              ))}
            </Row>
          </Callout>
        ) : null}
      </Section>
      {above === null ? null : <Archive title={t('export.below')} path={`/pages/${above}/export`} act={act} />}
      <List>
        <ListItem title={fill(t('export.back'), { title })} to={back} leading={[{ kind: 'icon', icon: 'note', label: t('page') }]} />
      </List>
    </Frame>
  )
}
