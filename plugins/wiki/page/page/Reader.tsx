import { Icon, Image, List, ListItem, RichText, Row, Section, Stack, useT, type Doc, type IconName, type Signal } from '@a-cloud/ui'
import { reading, type Part } from '../shared/reading.ts'
import type { Node, Picture } from '../shared/types.ts'
import { Children } from './Children.tsx'

const PANELS: Record<string, { icon: IconName; signal: Signal }> = {
  info: { icon: 'note', signal: 'blue' },
  note: { icon: 'bookmark', signal: 'violet' },
  warning: { icon: 'flag', signal: 'amber' },
  success: { icon: 'check', signal: 'green' },
}

type Props = { label: string; doc: Doc | null; images?: Picture[]; pages?: Node[] }

function Piece({ part, label, pages }: { part: Part; label: string; pages: Node[] }) {
  const t = useT()
  if (part.kind === 'text') return <RichText label={label} value={part.doc} readOnly />
  if (part.kind === 'picture') return <Image file={part.file} alt={part.alt || t('page.picture')} />
  if (part.kind === 'children') return <Children pages={pages} />
  if (part.kind === 'toc') {
    return (
      <List label={t('toc')}>
        {part.lines.map((line, at) => (
          <ListItem key={at} title={line.slice(0, 500)} />
        ))}
      </List>
    )
  }
  const inner = part.parts.map((one, at) => <Piece key={at} part={one} label={label} pages={pages} />)
  if (part.kind === 'expand') return <Section title={part.title.slice(0, 500) || '…'}>{inner}</Section>
  const look = PANELS[part.tone] ?? { icon: 'note' as const, signal: 'blue' as const }
  return (
    <Row gap={3}>
      <Icon icon={look.icon} label={t(`panel.${part.tone}`)} signal={look.signal} framed />
      <Stack gap={1}>{inner}</Stack>
    </Row>
  )
}

export function Reader({ label, doc, images = [], pages = [] }: Props) {
  return reading(doc, images).map((part, at) => <Piece key={at} part={part} label={label} pages={pages} />)
}
