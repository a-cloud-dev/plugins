import { RichText, Row, TitleField, useState, useT, type Doc, type EditorHandle } from '@a-cloud/ui'
import type { StatusLine } from './StatusLine.tsx'
import { paragraph } from '../shared/doc.ts'
import type { Fill, Offer, Picture } from '../shared/types.ts'
import { useBlocks } from '../shared/blocks.ts'
import { useMentions } from '../shared/people.ts'
import { usePages } from '../shared/pages.ts'

type Text = { title: string; doc: Doc | null }
type Props = Text & { below: ReturnType<typeof StatusLine>; page: number; space?: number; room: number | null; editor?: EditorHandle; locked: boolean; fills: Fill[]; offers: Offer[]; emoji: string; images: Picture[]; onChange: (changes: { title?: string; doc?: Doc }) => void; onFile: (file: string) => void }

const MOST_TITLE = 250

export function Canvas({ below, page, space, room, editor, locked, fills, offers, title, emoji, doc, images, onChange, onFile }: Props) {
  const t = useT()
  const mentions = useMentions()
  const blocks = useBlocks(page, doc, fills, offers)
  const pages = usePages(page, space)
  const [fresh] = useState(title === '')
  return (
    <>
      <TitleField label={t('page.title')} placeholder={t('page.title.placeholder')} value={title} mark={emoji || undefined} autoFocus={fresh} onChange={(next) => onChange({ title: next.slice(0, MOST_TITLE) })} />
      {below === null ? null : <Row gap={2}>{below}</Row>}
      <RichText
        editor={editor}
        label={t('edit.canvas')}
        placeholder={t('edit.placeholder')}
        value={doc}
        session={room === null ? undefined : { kind: 'room', id: String(room) }}
        readOnly={locked}
        images={images}
        found={mentions.found}
        blocks={blocks}
        pages={pages.found}
        onChange={(next) => onChange({ doc: next ?? { type: 'doc', content: [paragraph()] } })}
        onSearch={mentions.onSearch}
        onPagesearch={pages.onSearch}
        onUpload={({ id: file }) => onFile(file)}
      />
    </>
  )
}
