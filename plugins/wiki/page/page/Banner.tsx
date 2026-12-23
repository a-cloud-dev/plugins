import { Image, List, ListItem, Row, Section, Stack, Avatar, useT } from '@a-cloud/ui'
import { when } from '../shared/format.ts'
import type { Attachment, PageInfo, SpaceHome } from '../shared/types.ts'

export function Banner({ page, attachments, drawn }: { page: PageInfo; attachments: Attachment[]; drawn: boolean }) {
  const t = useT()
  const own = attachments.find((one) => page.cover === `attachment:${one.id}`)
  if (own) return <Image file={`picture-${own.id}`} alt={t('look.cover')} />
  return drawn ? <Image file="banner" alt="" /> : null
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
