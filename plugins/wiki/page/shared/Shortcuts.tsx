import { List, ListItem, NavItem, NavSection, Section, Stack, useT } from '@a-cloud/ui'
import { PagePicker } from '../dialogs/PagePicker.tsx'
import type { Act } from './act.ts'
import { named } from './format.ts'
import type { FrameData, Shortcut, Space } from './types.ts'

export const setShortcut = (act: Act, space: Space, page: number, on: boolean, before?: number, done?: string) =>
  void act.run('put', `/spaces/${space.key}/shortcuts/${page}`, { on, before: before ?? null }, done)

export function ShortcutNav({ frame }: { frame: FrameData }) {
  const t = useT()
  if (frame.shortcuts.length === 0) return null
  return (
    <NavSection title={t('shortcuts')}>
      {frame.shortcuts.map((one) => (
        <NavItem key={one.page} label={named(one.emoji, one.title)} icon="bookmark" to={`/pages/${one.page}`} />
      ))}
    </NavSection>
  )
}

export function ShortcutSettings({ space, shortcuts, act }: { space: Space; shortcuts: Shortcut[]; act: Act }) {
  const t = useT()
  const change = (at: number, action: string) => {
    const [page, above] = [shortcuts[at]?.page, shortcuts[at - 1]?.page]
    if (page === undefined) return
    if (action === 'remove') setShortcut(act, space, page, false)
    else if (above !== undefined) setShortcut(act, space, page, true, above)
  }
  return (
    <Section title={t('shortcuts')} hint={t('shortcuts.hint')}>
      <Stack gap={3}>
        <List label={t('shortcuts')} empty={t('shortcuts.empty')}>
          {shortcuts.map((one, at) => (
            <ListItem
              key={one.page}
              title={named(one.emoji, one.title)}
              to={`/pages/${one.page}`}
              actions={[
                { id: 'up', icon: 'arrow-up', label: t('shortcuts.up'), disabled: at === 0 },
                { id: 'remove', icon: 'close', label: t('shortcuts.remove') },
              ]}
              onAction={(action) => change(at, action)}
            />
          ))}
        </List>
        <PagePicker label={t('shortcuts.add')} near={space.id} onPick={(page) => setShortcut(act, space, page.id, true)} />
      </Stack>
    </Section>
  )
}
