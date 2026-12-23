import { FileField, FileLink, Hotkey, IconButton, List, ListItem, Menu, Row, Section, Spacer, Stack, Tag, Text, TextField, ToggleChip, useState, useT, useVisit } from '@a-cloud/ui'
import { useAsk, type Act } from '../shared/act.ts'
import { fill, size, when } from '../shared/format.ts'
import type { Attachment, PageInfo, Reaction } from '../shared/types.ts'

export const REACTIONS = ['👍', '❤️', '🎉', '😄', '🤔', '👀']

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
        <Reactions page={page} reactions={reactions} act={act} />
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

function Reactions({ page, reactions, act }: { page: PageInfo; reactions: Reaction[]; act: Act }) {
  const t = useT()
  const react = (emoji: string, on: boolean) => void act.run('put', `/pages/${page.id}/reaction`, { emoji, on })
  const used = reactions.filter((one) => one.count > 0)
  const free = REACTIONS.filter((emoji) => !used.some((one) => one.emoji === emoji))
  return (
    <>
      {used.map((one) => (
        <ToggleChip key={one.emoji} label={`${one.emoji} ${one.count}`} pressed={one.mine} onChange={(on) => react(one.emoji, on)} />
      ))}
      {free.length > 0 ? <Menu label={t('reactions.add')} icon="plus" items={free.map((emoji) => ({ id: emoji, label: emoji }))} onChoose={(emoji) => react(emoji, true)} /> : null}
    </>
  )
}

type FileProps = { page: PageInfo; attachments: Attachment[]; adding: boolean; canEdit: boolean; act: Act }

export function Attachments({ page, attachments, adding, canEdit, act }: FileProps) {
  const t = useT()
  const visit = useVisit()
  const [error, setError] = useState<string | undefined>()
  const [sent, setSent] = useState(0)
  if (attachments.length === 0 && !adding) return null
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
              {size(t, one.size)}
            </Text>
            <Spacer />
            {canEdit ? <IconButton icon="trash" label={fill(t('attach.delete'), { name: one.name })} onPress={() => void act.run('delete', `/attachments/${one.id}`)} /> : null}
          </Row>
        ))}
        {canEdit && adding ? <FileField label={t('attach.add')} multiple clearing={sent} error={error} onChange={(files) => void attach(files)} /> : null}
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
