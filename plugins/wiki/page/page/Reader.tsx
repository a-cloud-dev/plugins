import { Callout, Image, List, ListItem, RichText, Section, useT, type Doc } from '@a-cloud/ui'
import { reading, type Part } from '../shared/reading.ts'
import type { Node, Picture } from '../shared/types.ts'
import { Children } from './Children.tsx'

const TONES: Record<string, 'info' | 'warning'> = { warning: 'warning' }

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
  return <Callout tone={TONES[part.tone] ?? 'info'}>{inner}</Callout>
}

export function Reader({ label, doc, images = [], pages = [] }: Props) {
  return reading(doc, images).map((part, at) => <Piece key={at} part={part} label={label} pages={pages} />)
}
