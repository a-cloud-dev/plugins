import { Empty, Section, Stack, useMemo, useT, type Doc } from '@a-cloud/ui'
import { keysIn } from '../shared/blocks.ts'
import { withContents } from '../shared/contents.ts'
import { isBlank } from '../shared/doc.ts'
import type { Fill, Node, Picture } from '../shared/types.ts'
import { Children } from './Children.tsx'
import { Reader, type Marks } from './Reader.tsx'

type Props = { canEdit?: boolean; title: string; doc: Doc | null; images: Picture[]; pages: Node[]; fills: Fill[]; marks: Marks; onTick?: (item: number, done: boolean) => void }

export function Content({ canEdit = false, title, doc, images, pages, fills, marks, onTick }: Props) {
  const t = useT()
  const shown = useMemo(() => withContents(doc, t('contents')), [doc])
  const listed = keysIn(doc).includes('children')
  return (
    <Stack gap={3}>
      <Reader label={title} doc={shown} images={images} fills={fills} marks={marks} onTick={onTick} />
      {isBlank(doc) && pages.length === 0 ? <Empty title={t('page.blank')} body={canEdit ? t('page.blank.body') : undefined} icon="note" /> : null}
      {!listed && pages.length > 0 ? (
        <Section title={t('children')}>
          <Children pages={pages} />
        </Section>
      ) : null}
    </Stack>
  )
}
