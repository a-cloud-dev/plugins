import { Hotkey, IconButton, List, ListItem, Row, Section, Stack, Tag, TextField, ToggleChip, useState, useT } from '@a-cloud/ui'
import { useAsk, type Act } from '../shared/act.ts'
import type { PageInfo, Reaction } from '../shared/types.ts'
import { Reactions } from './Reactions.tsx'

type LabelProps = { page: PageInfo; labels: string[]; space: string; reactions: Reaction[]; canEdit: boolean; act: Act }

export function Labels({ page, labels, space, reactions, canEdit, act }: LabelProps) {
  const t = useT()
  const { ask } = useAsk()
  const [known, setKnown] = useState<string[]>([])
  const [typing, setTyping] = useState(false)
  const type = async () => {
    setTyping(true)
    setKnown(await ask<string[]>(`/spaces/${space}/labels`, []))
  }
  const save = (next: string[]) => act.run('put', `/pages/${page.id}/labels`, { labels: next })
  const commit = async (text: string) => {
    if (await save(text.split(',').map((label) => label.trim()).filter(Boolean))) setTyping(false)
  }
  const offered = known.filter((label) => !labels.includes(label)).slice(0, 8)
  return (
    <Stack gap={2}>
      <Row gap={1} wrap>
        {labels.map((label) => (
          <Tag key={label} label={label} icon="tag" to={`/search?label=${encodeURIComponent(label)}`} />
        ))}
        {canEdit ? <IconButton icon={typing ? 'close' : 'tag'} label={t('labels.edit')} onPress={() => (typing ? setTyping(false) : void type())} /> : null}
        {canEdit ? <Hotkey keys="l" label={t('labels.edit')} onPress={() => void type()} /> : null}
        <Reactions path={`/pages/${page.id}`} reactions={reactions} act={act} />
      </Row>
      {typing ? <TextField label={t('labels.edit')} hint={t('labels.hint')} value={labels.join(', ')} autoFocus onCommit={(text) => void commit(text)} /> : null}
      {typing && offered.length > 0 ? (
        <Row gap={1} wrap>
          {offered.map((label) => (
            <ToggleChip key={label} label={label} pressed={false} onChange={() => void save([...labels, label])} />
          ))}
        </Row>
      ) : null}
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
