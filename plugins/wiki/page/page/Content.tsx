import { Empty, Image, List, ListItem, RichText, Section, Stack, useT, type Doc } from '@a-cloud/ui'
import { parts } from '../shared/doc.ts'
import type { Node, Picture } from '../shared/types.ts'

export function Children({ pages }: { pages: Node[] }) {
  const t = useT()
  return (
    <List label={t('children')} empty={t('children.empty')}>
      {pages.map((page) => (
        <ListItem
          key={page.id}
          title={page.title || t('untitled')}
          to={`/pages/${page.id}`}
          leading={[page.emoji === '' ? { kind: 'icon', icon: 'note', label: t('page') } : { kind: 'text', text: page.emoji }]}
          trailing={page.published ? undefined : [{ kind: 'chip', label: t('page.unpublished'), signal: 'amber' }]}
        />
      ))}
    </List>
  )
}

export function Content({ title, doc, images, pages }: { title: string; doc: Doc | null; images: Picture[]; pages: Node[] }) {
  const t = useT()
  const shown = parts(doc, images)
  const listed = shown.some((part) => part.kind === 'children')
  return (
    <Stack gap={3}>
      {shown.length === 0 ? <Empty title={t('page.blank')} body={t('page.blank.body')} icon="note" /> : null}
      {shown.map((part, at) => {
        if (part.kind === 'picture') return <Image key={at} file={part.file} alt={part.alt || t('page.picture')} />
        if (part.kind === 'children') return <Children key={at} pages={pages} />
        return <RichText key={at} label={title} value={part.doc} readOnly />
      })}
      {!listed && pages.length > 0 ? (
        <Section title={t('children')}>
          <Children pages={pages} />
        </Section>
      ) : null}
    </Stack>
  )
}
