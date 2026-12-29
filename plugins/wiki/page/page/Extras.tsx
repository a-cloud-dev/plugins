import { Hotkey, IconButton, List, ListItem, Reactions, Row, Section, Stack, Tag, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { LabelField } from '../shared/LabelField.tsx'
import type { PageInfo, Reaction } from '../shared/types.ts'

type LabelProps = { page: PageInfo; labels: string[]; space: string; reactions: Reaction[]; canEdit: boolean; act: Act }

export function Labels({ page, labels, space, reactions, canEdit, act }: LabelProps) {
  const t = useT()
  const [typing, setTyping] = useState(false)
  const [wanted, setWanted] = useState<string[] | null>(null)
  const save = async (next: string[]) => {
    setWanted(next)
    await act.run('put', `/pages/${page.id}/labels`, { labels: next })
    setWanted((now) => (now === next ? null : now))
  }
  return (
    <Stack gap={2}>
      <Row gap={1} wrap>
        {typing
          ? null
          : labels.map((label) => <Tag key={label} label={label} icon="tag" to={`/search?label=${encodeURIComponent(label)}`} />)}
        {canEdit ? <IconButton icon={typing ? 'close' : 'tag'} label={t(typing ? 'close' : 'labels.edit')} onPress={() => setTyping(!typing)} /> : null}
        {canEdit ? <Hotkey keys="l" label={t('labels.edit')} onPress={() => setTyping(true)} /> : null}
        <Reactions given={reactions} onReact={(reaction) => void act.run('put', `/pages/${page.id}/reaction`, reaction)} />
      </Row>
      {typing ? <LabelField space={space} values={wanted ?? labels} onChange={(next) => void save(next)} /> : null}
    </Stack>
  )
}

export function Backlinks({ pages }: { pages: { id: number; title: string }[] }) {
  const t = useT()
  if (pages.length === 0) return null
  return (
    <Section title={t('backlinks')}>
      <List>
        {pages.map((page) => (
          <ListItem key={page.id} title={page.title || t('untitled')} to={`/pages/${page.id}`} leading={[{ kind: 'icon', icon: 'link', label: t('page') }]} />
        ))}
      </List>
    </Section>
  )
}
