import { FileField, FileLink, Hotkey, IconButton, List, ListItem, Popover, Row, Section, Spacer, Stack, Tag, Text, TextField, ToggleChip, useState, useT, useVisit } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { fill, size, when } from '../shared/format.ts'
import type { Attachment, PageInfo, Reaction } from '../shared/types.ts'

export const REACTIONS = ['👍', '❤️', '🎉', '😄', '🤔', '👀']

export function Labels({ page, labels, known, canEdit, act }: { page: PageInfo; labels: string[]; known: string[]; canEdit: boolean; act: Act }) {
  const t = useT()
  const [typing, setTyping] = useState(false)
  const save = (next: string[]) => act.run('put', `/pages/${page.id}/labels`, { labels: next })
  const commit = async (text: string) => {
    if (await save(text.split(',').map((label) => label.trim()).filter(Boolean))) setTyping(false)
  }
  const offered = known.filter((label) => !labels.includes(label)).slice(0, 8)
  if (labels.length === 0 && !canEdit) return null
  return (
    <Stack gap={2}>
      <Row gap={1} wrap>
        <Text tone="muted">{t('labels')}</Text>
        {labels.map((label) => (
          <Tag key={label} label={label} icon="tag" to={`/search?label=${encodeURIComponent(label)}`} />
        ))}
        {canEdit ? <IconButton icon={typing ? 'close' : labels.length === 0 ? 'plus' : 'edit'} label={t('labels.edit')} onPress={() => setTyping(!typing)} /> : null}
        {canEdit ? <Hotkey keys="l" label={t('labels.edit')} onPress={() => setTyping(true)} /> : null}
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

export function Reactions({ page, reactions, act }: { page: PageInfo; reactions: Reaction[]; act: Act }) {
  const t = useT()
  const react = (emoji: string, on: boolean) => void act.run('put', `/pages/${page.id}/reaction`, { emoji, on })
  const used = reactions.filter((one) => one.count > 0)
  const free = REACTIONS.filter((emoji) => !used.some((one) => one.emoji === emoji))
  return (
    <Row gap={1} wrap>
      {used.map((one) => (
        <ToggleChip key={one.emoji} label={`${one.emoji} ${one.count}`} pressed={one.mine} onChange={(on) => react(one.emoji, on)} />
      ))}
      {free.length > 0 ? (
        <Popover label={t('reactions.add')}>
          <Row gap={1}>
            {free.map((emoji) => (
              <ToggleChip key={emoji} label={emoji} pressed={false} onChange={() => react(emoji, true)} />
            ))}
          </Row>
        </Popover>
      ) : null}
    </Row>
  )
}

export function Attachments({ page, attachments, canEdit, act }: { page: PageInfo; attachments: Attachment[]; canEdit: boolean; act: Act }) {
  const t = useT()
  const visit = useVisit()
  const [error, setError] = useState<string | undefined>()
  const [sent, setSent] = useState(0)
  if (attachments.length === 0 && !canEdit) return null
  const attach = async (files: readonly { id: string }[]) => {
    if (files.length === 0) return
    const errors = await visit('post', `/pages/${page.id}/attachments`, {}, { files: files.map((file) => file.id) })
    const [failure] = Object.values(errors)
    setError(failure)
    if (failure === undefined) setSent(sent + 1)
  }
  return (
    <Section title={fill(t('attach.count'), { n: attachments.length })}>
      <Stack gap={2}>
        {attachments.map((one) => (
          <Row key={one.id} gap={3}>
            <FileLink label={one.name} file={`file-${one.id}`} />
            <Text tone="muted" size="small">
              {`${size(t, one.size)} · ${one.owner} · ${when(t, one.created_at)}`}
            </Text>
            <Spacer />
            {canEdit ? <IconButton icon="trash" label={fill(t('attach.delete'), { name: one.name })} onPress={() => void act.run('delete', `/attachments/${one.id}`, undefined, t('attach.deleted'))} /> : null}
          </Row>
        ))}
        {canEdit ? <FileField label={t('attach.add')} multiple clearing={sent} error={error} onChange={(files) => void attach(files)} /> : null}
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
