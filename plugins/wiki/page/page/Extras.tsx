import { Hotkey, IconButton, List, ListItem, Reactions, Row, SearchField, Section, Stack, Tag, Text, ToggleChip, useEffect, useRef, useState, useT } from '@a-cloud/ui'
import { useAsk, type Act } from '../shared/act.ts'
import type { PageInfo, Reaction } from '../shared/types.ts'

type LabelProps = { page: PageInfo; labels: string[]; space: string; reactions: Reaction[]; canEdit: boolean; act: Act }

const MOST_OFFERED = 8
const sorted = (labels: string[], query: string): string[] => [...labels.filter((label) => label.startsWith(query)), ...labels.filter((label) => !label.startsWith(query) && label.includes(query))].slice(0, MOST_OFFERED)

function Labelling({ page, labels, space, act, onClose }: Pick<LabelProps, 'page' | 'labels' | 'space' | 'act'> & { onClose: () => void }) {
  const t = useT()
  const { ask } = useAsk()
  const [known, setKnown] = useState<string[]>([])
  const [text, setText] = useState('')
  useEffect(() => void ask<string[]>(`/spaces/${space}/labels`, []).then(setKnown), [space])
  const [wanted, setWanted] = useState<string[] | null>(null)
  const latest = useRef(labels)
  if (wanted === null) latest.current = labels
  const shown = wanted ?? labels
  const save = async (next: string[]) => {
    latest.current = next
    setWanted(next)
    await act.run('put', `/pages/${page.id}/labels`, { labels: next })
    if (latest.current === next) setWanted(null)
  }
  const add = (typed: string) => {
    const more = typed.split(',').map((label) => label.trim()).filter(Boolean)
    setText('')
    if (more.length === 0) onClose()
    else void save([...latest.current, ...more])
  }
  const offered = sorted(known.filter((label) => !shown.includes(label)), text.trim().toLowerCase())
  return (
    <Stack gap={2}>
      <SearchField label={t('labels.edit')} placeholder={t('labels.add')} value={text} autoFocus onChange={(next) => (next.includes(',') ? add(next) : setText(next))} onSubmit={add} />
      <Text tone="muted" size="small">
        {t('labels.hint')}
      </Text>
      <Row gap={1} wrap>
        {shown.map((label) => (
          <ToggleChip key={label} label={label} pressed onChange={() => void save(latest.current.filter((one) => one !== label))} />
        ))}
        {offered.map((label) => (
          <ToggleChip key={label} label={label} pressed={false} onChange={() => add(label)} />
        ))}
      </Row>
    </Stack>
  )
}

export function Labels({ page, labels, space, reactions, canEdit, act }: LabelProps) {
  const t = useT()
  const [typing, setTyping] = useState(false)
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
      {typing ? <Labelling page={page} labels={labels} space={space} act={act} onClose={() => setTyping(false)} /> : null}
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
