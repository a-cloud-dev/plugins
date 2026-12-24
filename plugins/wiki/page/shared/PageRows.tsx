import { List, ListItem, useT } from '@a-cloud/ui'
import { when } from './format.ts'
import type { Recent } from './types.ts'

type Props = { label: string; pages: Recent[]; edit?: boolean; undated?: boolean; rest?: { label: string; to: string } }

export function PageRows({ label, pages, edit = false, undated = false, rest }: Props) {
  const t = useT()
  return (
    <List label={label}>
      {pages.map((page) => (
        <ListItem
          key={page.id}
          title={page.title || t('untitled')}
          description={page.space}
          meta={undated ? undefined : when(t, page.at)}
          oneLine
          leading={[page.emoji === '' ? { kind: 'icon', icon: 'note', label: t('page') } : { kind: 'text', text: page.emoji }]}
          to={edit ? `/pages/${page.id}/edit` : `/pages/${page.id}`}
        />
      ))}
      {rest ? <ListItem title={rest.label} to={rest.to} /> : null}
    </List>
  )
}
