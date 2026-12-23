import { AppHeader, Button, Callout, List, ListItem, Row, Section, Spacer, Text, ToggleChip, useT, useVisit } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { Archive } from '../shared/Archive.tsx'
import { fill } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import type { FrameData } from '../shared/types.ts'

export type ExportData = { frame: FrameData; above: number | null; title: string; back: string; pages: number; part: number; parts: number; markdown: string; html: string; word: string }

const ICONS = { word: 'note', html: 'app', markdown: 'list' } as const

export function ExportFiles({ frame, above, title, back, pages, part, parts, markdown, html, word }: ExportData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const files = [
    { kind: 'word', file: word },
    { kind: 'html', file: html },
    { kind: 'markdown', file: markdown },
  ] as const
  return (
    <Frame title={fill(t('export.title'), { title })} frame={frame} at="page" act={act} readable>
      <AppHeader title={fill(t('export.title'), { title })}>
        <Spacer />
        <Button onPress={() => void visit('get', back)}>{t(back.startsWith('/pages/') ? 'history.back' : 'export.back')}</Button>
      </AppHeader>
      <Section title={t('export.ready')}>
        <Text tone="muted">{fill(t(pages === 1 ? 'export.page' : 'export.pages'), { n: pages })}</Text>
        <List label={t('export.ready')}>
          {files.map(({ kind, file }) => (
            <ListItem key={kind} title={t(`export.${kind}`)} description={t(`export.${kind}.good`)} file={file} leading={[{ kind: 'icon', icon: ICONS[kind], label: t(`export.${kind}`) }]} trailing={[{ kind: 'icon', icon: 'download', label: t('export.download') }]} />
          ))}
        </List>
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
    </Frame>
  )
}
