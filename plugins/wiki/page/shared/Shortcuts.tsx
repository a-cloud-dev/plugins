import { Button, Form, List, ListItem, NavItem, NavSection, Row, Stack, Text, TextField, useNarrow, useState, useT } from '@a-cloud/ui'
import { PagePicker } from '../dialogs/PagePicker.tsx'
import type { Act } from './act.ts'
import { named } from './format.ts'
import type { FrameData, Shortcut, Space } from './types.ts'

const withoutScheme = (address: string): string => address.replace(/^(https:\/\/|mailto:)/, '')

export const setShortcut = (act: Act, space: Space, page: number, on: boolean) => void act.run('put', `/spaces/${space.key}/shortcuts/${page}`, { on })

export function ShortcutNav({ frame }: { frame: FrameData }) {
  const t = useT()
  if (frame.shortcuts.length === 0) return null
  return (
    <NavSection title={t('shortcuts')}>
      {frame.shortcuts.map((one) => (
        <NavItem key={one.id} label={named(one.emoji, one.title)} icon={one.address === null ? 'bookmark' : 'link'} to={one.address ?? `/pages/${one.page}`} />
      ))}
    </NavSection>
  )
}

function NewLink({ space, act }: { space: Space; act: Act }) {
  const t = useT()
  const isNarrow = useNarrow()
  const [link, setLink] = useState({ address: '', title: '' })
  const add = async () => {
    if (link.address.trim() === '' || act.busy) return
    if (await act.run('post', `/spaces/${space.key}/links`, link)) setLink({ address: '', title: '' })
  }
  const fields = (
    <>
      <TextField label={t('shortcuts.address')} placeholder="https://" maxLength={2000} value={link.address} onChange={(address) => setLink({ ...link, address })} />
      <TextField label={t('shortcuts.name')} maxLength={80} value={link.title} onChange={(title) => setLink({ ...link, title })} />
      <Button type="submit" disabled={act.busy || link.address.trim() === ''}>
        {t('shortcuts.link')}
      </Button>
    </>
  )
  return <Form onSubmit={() => void add()}>{isNarrow ? <Stack gap={2}>{fields}</Stack> : <Row gap={2} align="end">{fields}</Row>}</Form>
}

export function ShortcutSettings({ space, shortcuts, act }: { space: Space; shortcuts: Shortcut[]; act: Act }) {
  const t = useT()
  const change = (at: number, action: string) => {
    const [one, above] = [shortcuts[at], shortcuts[at - 1]]
    if (one === undefined) return
    const path = `/spaces/${space.key}/links/${one.id}`
    if (action === 'remove') void act.run('delete', path)
    else if (above !== undefined) void act.run('put', path, { before: above.id })
  }
  return (
    <Stack gap={3}>
      <Text tone="muted">{t('shortcuts.hint')}</Text>
      <List label={t('shortcuts')} empty={t('shortcuts.empty')}>
        {shortcuts.map((one, at) => (
          <ListItem
            key={one.id}
            title={named(one.emoji, one.title)}
            description={one.address === null ? undefined : withoutScheme(one.address)}
            to={one.address === null ? `/pages/${one.page}` : undefined}
            actions={[
              { id: 'up', icon: 'arrow-up', label: t('shortcuts.up'), disabled: at === 0 },
              { id: 'remove', icon: 'close', label: t('shortcuts.remove') },
            ]}
            onAction={(action) => change(at, action)}
          />
        ))}
      </List>
      <NewLink space={space} act={act} />
      <PagePicker label={t('shortcuts.add')} near={space.id} onPick={(page) => setShortcut(act, space, page.id, true)} />
    </Stack>
  )
}
