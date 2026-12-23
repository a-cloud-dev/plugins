import { DropArea, FileField, FileLink, Hotkey, IconButton, List, ListItem, Row, Section, Spacer, Stack, Tag, Text, TextField, ToggleChip, useRef, useState, useT, useVisit } from '@a-cloud/ui'
import { useAsk, type Act } from '../shared/act.ts'
import { fill, size, when } from '../shared/format.ts'
import type { Attachment, PageInfo, Reaction } from '../shared/types.ts'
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

type FileProps = { page: PageInfo; attachments: Attachment[]; adding: boolean; canEdit: boolean; act: Act }

export function Attachments({ page, attachments, adding, canEdit, act }: FileProps) {
  const t = useT()
  const visit = useVisit()
  const [error, setError] = useState<string | undefined>()
  const sent = useRef(new Set<string>())
  const line = useRef<Promise<unknown>>(Promise.resolve())
  const send = async (files: string[]) => {
    const [failure] = Object.values(await visit('post', `/pages/${page.id}/attachments`, {}, { files }))
    setError(failure)
  }
  const attach = (files: readonly { id: string }[]) => {
    const fresh = files.map((file) => file.id).filter((id) => !sent.current.has(id))
    if (fresh.length === 0) return
    fresh.forEach((id) => sent.current.add(id))
    line.current = line.current.then(() => send(fresh))
  }
  const drop = canEdit ? <DropArea label={t('attach.drop')} onDrop={attach} /> : null
  if (attachments.length === 0 && !adding && error === undefined) return drop
  return (
    <Section title={fill(t('attach.count'), { n: attachments.length })}>
      <Stack gap={2}>
        {drop}
        {error !== undefined && !adding ? <Text tone="danger">{error}</Text> : null}
        {attachments.map((one) => (
          <Row key={one.id} gap={3}>
            <FileLink label={one.name} file={`file-${one.id}`} />
            <Text tone="muted" size="small">
              {size(t, one.size)}
            </Text>
            <Spacer />
            {canEdit ? <IconButton icon="trash" label={fill(t('attach.delete'), { name: one.name })} onPress={() => void act.run('delete', `/attachments/${one.id}`)} /> : null}
          </Row>
        ))}
        {canEdit && adding ? <FileField label={t('attach.add')} multiple error={error} onChange={attach} /> : null}
      </Stack>
    </Section>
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
