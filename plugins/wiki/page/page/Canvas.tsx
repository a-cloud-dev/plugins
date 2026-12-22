import { RichText, Stack, TextField, useRef, useState, useT, type Doc } from '@a-cloud/ui'
import { headline, isHeadline, paragraph, plain } from '../shared/doc.ts'
import type { Picture } from '../shared/types.ts'
import { useMentions } from '../shared/people.ts'

type Text = { title: string; doc: Doc }
type Props = Text & { images: Picture[]; onChange: (changes: Partial<Text>) => void; onFile: (file: string) => void }

export function Canvas({ title, doc, images, onChange, onFile }: Props) {
  const t = useT()
  const mentions = useMentions()
  const [inline] = useState(title !== '')
  const head = useRef<Doc>(headline(title))
  const write = (next: Doc | null) => {
    const [first, ...rest] = next?.content ?? []
    if (!inline) return onChange({ doc: next ?? { type: 'doc', content: [paragraph()] } })
    head.current = first && isHeadline(first) ? first : headline('')
    const body = first && !isHeadline(first) ? [first, ...rest] : rest
    onChange({ title: plain(head.current).trim(), doc: { type: 'doc', content: body.length > 0 ? body : [{ type: 'paragraph' }] } })
  }
  const shown: Doc = inline ? { type: 'doc', content: [head.current, ...(doc.content ?? [])] } : doc
  return (
    <Stack gap={3}>
      {inline ? null : <TextField label={t('page.title')} placeholder={t('page.title.placeholder')} maxLength={250} value={title} autoFocus onChange={(next) => onChange({ title: next })} />}
      <RichText label={t('edit.canvas')} value={shown} images={images} found={mentions.found} onChange={write} onSearch={mentions.onSearch} onUpload={({ id: file }) => onFile(file)} />
    </Stack>
  )
}
