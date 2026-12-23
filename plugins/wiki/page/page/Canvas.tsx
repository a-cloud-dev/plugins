import { RichText, TitleField, useState, useT, type Doc } from '@a-cloud/ui'
import { paragraph } from '../shared/doc.ts'
import type { Picture } from '../shared/types.ts'
import { useMentions } from '../shared/people.ts'

type Text = { title: string; doc: Doc }
type Props = Text & { emoji: string; images: Picture[]; onChange: (changes: Partial<Text>) => void; onFile: (file: string) => void }

const MOST_TITLE = 250

export function Canvas({ title, emoji, doc, images, onChange, onFile }: Props) {
  const t = useT()
  const mentions = useMentions()
  const [fresh] = useState(title === '')
  return (
    <>
      <TitleField label={t('page.title')} placeholder={t('page.title.placeholder')} value={title} mark={emoji || undefined} autoFocus={fresh} onChange={(next) => onChange({ title: next.slice(0, MOST_TITLE) })} />
      <RichText
        label={t('edit.canvas')}
        placeholder={t('edit.placeholder')}
        value={doc}
        images={images}
        found={mentions.found}
        onChange={(next) => onChange({ doc: next ?? { type: 'doc', content: [paragraph()] } })}
        onSearch={mentions.onSearch}
        onUpload={({ id: file }) => onFile(file)}
      />
    </>
  )
}
