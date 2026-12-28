import { List, ListItem, useNarrow, useT } from '@a-cloud/ui'
import { when } from './format.ts'
import type { Recent } from './types.ts'

type Props = { label: string; pages: Recent[]; edit?: boolean; time?: 'beside' | 'below' | 'none'; rest?: { label: string; to: string } }

export function PageRows({ label, pages, edit = false, time = 'beside', rest }: Props) {
  const t = useT()
  const isBelow = useNarrow() ? time !== 'none' : time === 'below'
  return (
    <List label={label}>
      {pages.map((page) => (
        <ListItem
          key={page.id}
          title={page.title || t('untitled')}
          description={isBelow ? `${page.space} · ${when(t, page.at)}` : page.space}
          meta={isBelow || time === 'none' ? undefined : when(t, page.at)}
          oneLine
          leading={[page.emoji === '' ? { kind: 'icon', icon: 'note', label: t('page') } : { kind: 'text', text: page.emoji }]}
          to={edit ? `/pages/${page.id}/edit` : `/pages/${page.id}`}
        />
      ))}
      {rest ? <ListItem title={rest.label} to={rest.to} /> : null}
    </List>
  )
}
