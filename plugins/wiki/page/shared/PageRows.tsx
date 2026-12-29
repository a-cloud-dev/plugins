import { List, ListItem, useFormat, useNarrow, useT } from '@a-cloud/ui'
import type { turning } from './part.ts'
import type { Recent } from './types.ts'

type Props = { label: string; pages: Recent[]; edit?: boolean; time?: 'beside' | 'below' | 'none'; rest?: { label: string; to: string }; turning?: ReturnType<typeof turning> }

export function PageRows({ label, pages, edit = false, time = 'beside', rest, turning: turned = {} }: Props) {
  const t = useT()
  const { when } = useFormat()
  const isBelow = useNarrow() ? time !== 'none' : time === 'below'
  return (
    <List label={label} {...turned}>
      {pages.map((page) => (
        <ListItem
          key={page.id}
          title={page.title || t('untitled')}
          description={isBelow ? `${page.space} · ${when(page.at)}` : page.space}
          meta={isBelow || time === 'none' ? undefined : when(page.at)}
          oneLine
          leading={[page.emoji === '' ? { kind: 'icon', icon: 'note', label: t('page') } : { kind: 'text', text: page.emoji }]}
          to={edit ? `/pages/${page.id}/edit` : `/pages/${page.id}`}
        />
      ))}
      {rest ? <ListItem title={rest.label} to={rest.to} /> : null}
    </List>
  )
}
