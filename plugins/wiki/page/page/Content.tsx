import { Empty, Section, Stack, useT, type Doc } from '@a-cloud/ui'
import { headline } from '../shared/doc.ts'
import { reading } from '../shared/reading.ts'
import type { Node, Picture } from '../shared/types.ts'
import { Children } from './Children.tsx'
import { Reader } from './Reader.tsx'

export function Content({ title, doc, images, pages }: { title: string; doc: Doc | null; images: Picture[]; pages: Node[] }) {
  const t = useT()
  const shown = reading(doc, images)
  const titled: Doc = { type: 'doc', content: [headline(title), ...(shown.length === 0 ? [] : (doc?.content ?? []))] }
  const listed = shown.some((part) => part.kind === 'children')
  return (
    <Stack gap={3}>
      <Reader label={title} doc={titled} images={images} pages={pages} />
      {shown.length === 0 && pages.length === 0 ? <Empty title={t('page.blank')} body={t('page.blank.body')} icon="note" /> : null}
      {!listed && pages.length > 0 ? (
        <Section title={t('children')}>
          <Children pages={pages} />
        </Section>
      ) : null}
    </Stack>
  )
}
