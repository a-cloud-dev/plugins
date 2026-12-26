import { List, ListItem, useT } from '@a-cloud/ui'
import type { Node } from '../shared/types.ts'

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
