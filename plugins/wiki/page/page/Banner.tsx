import { Banner, List, ListItem, Row, Section, Stack, Avatar, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { when } from '../shared/format.ts'
import type { Attachment, PageInfo, SpaceHome } from '../shared/types.ts'

type CoverProps = { page: PageInfo; attachments: Attachment[]; drawn: boolean; home: boolean; canEdit: boolean; act: Act }

export function Cover({ page, attachments, drawn, home, canEdit, act }: CoverProps) {
  const t = useT()
  const own = attachments.find((one) => page.cover === `attachment:${one.id}`)
  const tools = canEdit
    ? {
        onChoose: (file: { id: string }) => void act.run('post', `/pages/${page.id}/cover`, {}, '', { files: [file.id] }),
        onRemove: () => void act.run('put', `/pages/${page.id}/look`, { emoji: page.emoji, cover: home ? 'none' : '' }),
      }
    : {}
  if (own === undefined) return drawn ? <Banner file="banner" {...tools} /> : null
  const move = canEdit ? { onMove: (at: number) => void act.run('put', `/pages/${page.id}/cover`, { at }) } : {}
  return <Banner file={`picture-${own.id}`} alt={t('look.cover')} position={page.cover_at ?? 50} {...tools} {...move} />
}

export function AboutSpace({ home }: { home: SpaceHome }) {
  const t = useT()
  return (
    <Stack gap={6}>
      {home.changed.length === 0 ? null : (
        <Section title={t('space.changed')}>
          <List label={t('space.changed')}>
            {home.changed.map((page) => (
              <ListItem
                key={page.id}
                title={page.title || t('untitled')}
                description={[page.editor, when(t, page.at)].filter(Boolean).join(' · ')}
                leading={[page.emoji === '' ? { kind: 'icon', icon: 'note', label: t('page') } : { kind: 'text', text: page.emoji }]}
                to={`/pages/${page.id}`}
              />
            ))}
          </List>
        </Section>
      )}
      {home.keepers.length === 0 ? null : (
        <Section title={t('space.keepers')}>
          <Row gap={3} wrap>
            {home.keepers.map((name, at) => (
              <Avatar key={at} name={name} showName />
            ))}
          </Row>
        </Section>
      )}
    </Stack>
  )
}
