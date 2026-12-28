import { CommandPicker, Hotkey, NavAction, NavItem, NavSection, Page, Text, Toast, useNarrow, useState, useT, useVisit } from '@a-cloud/ui'
import { NewSpace } from '../dialogs/NewSpace.tsx'
import { PageTree, useRelocate, type Typed } from './PageTree.tsx'
import type { Act } from './act.ts'
import { ShortcutNav } from './Shortcuts.tsx'
import { useBar, type Finder } from './bar.ts'
import { named } from './format.ts'
import { hasPersonal, reaches, type FrameData } from './types.ts'

type Place = 'overview' | 'mine' | 'spaces' | 'tasks' | 'search' | 'pages' | 'blog' | 'files' | 'trash' | 'settings' | 'page'
type Opened = 'page' | 'space' | null
type Props = { title: string; lead?: string; frame: FrameData; at: Place; act: Act; readable?: boolean; titled?: boolean; unsaved?: boolean; typed?: Typed; finder?: Finder; children?: Parameters<typeof Page>[0]['children'] }

type Nav = Pick<Props, 'frame' | 'at' | 'act' | 'typed'> & { onAdd: (parent: number | null) => void; onRelocate: ReturnType<typeof useRelocate>['open'] }

function SpaceNav({ frame, at, act, typed, onAdd, onRelocate }: Nav) {
  const t = useT()
  const { space, tree, page } = frame
  if (!space) return null
  const base = `/spaces/${space.key}`
  const canAdd = reaches(space.role, 'edit') && !space.archived
  return (
    <>
      <NavSection title={named(space.emoji, space.name)}>
        <NavItem label={t('nav.all')} icon="list" to={`${base}/pages`} active={at === 'pages'} />
        <NavItem label={t('blog')} icon="inbox" to={`${base}/blog`} active={at === 'blog' || frame.post} />
        <NavItem label={t('files')} icon="paperclip" to={`${base}/files`} active={at === 'files'} />
        {reaches(space.role, 'edit') ? <NavItem label={t('space.trash')} icon="trash" to={`${base}/trash`} active={at === 'trash'} /> : null}
        {reaches(space.role, 'admin') ? <NavItem label={t('space.settings')} icon="settings" to={`${base}/settings`} active={at === 'settings'} /> : null}
      </NavSection>
      <ShortcutNav frame={frame} />
      {tree.length > 0 ? (
        <NavSection title={t('nav.pages')} action={canAdd ? t('page.new') : undefined} onAction={canAdd ? () => onAdd(null) : undefined}>
          <PageTree frame={frame} act={act} typed={typed} onAdd={onAdd} onRelocate={onRelocate} />
        </NavSection>
      ) : null}
    </>
  )
}

function Keys({ onCreate }: { onCreate?: () => void }) {
  const t = useT()
  const visit = useVisit()
  return (
    <>
      <Hotkey keys="g d" label={t('nav.overview')} onPress={() => void visit('get', '/')} />
      <Hotkey keys="g s" label={t('nav.spaces')} onPress={() => void visit('get', '/spaces')} />
      <Hotkey keys="g t" label={t('nav.tasks')} onPress={() => void visit('get', '/tasks')} />
      {onCreate ? <Hotkey keys="c" label={t('page.new')} onPress={onCreate} /> : null}
    </>
  )
}

export function Frame({ title, lead, frame, at, act, readable = false, titled = false, unsaved, typed, finder, children }: Props) {
  const t = useT()
  const relocate = useRelocate(frame, act)
  const [opened, open] = useState<Opened>(null)
  const writable = frame.spaces.filter((space) => reaches(space.role, 'edit'))
  const here = frame.space && !frame.space.archived && reaches(frame.space.role, 'edit') ? frame.space : null
  const canCreate = writable.length > 0
  const start = (space: number, parent = here?.id === space && !frame.post ? frame.page : null) => {
    open(null)
    void act.run('post', '/pages', { space, parent, title: '', template: '' })
  }
  const create = () => {
    const only = here ?? (writable.length === 1 ? writable[0] : undefined)
    if (only) start(only.id)
    else open('page')
  }
  const settings = reaches(frame.space?.role, 'admin') ? `/spaces/${frame.space?.key}/settings` : undefined
  const bar = useBar(frame, finder, canCreate ? create : undefined)
  const isReading = useNarrow() && (at === 'page' || at === 'settings')
  const first = { label: t(canCreate ? 'page.new' : 'space.new'), icon: 'plus' as const, onPress: () => (canCreate ? create() : open('space')) }
  return (
    <Page title={title} lead={lead} settings={settings} width={readable ? 'readable' : 'full'} heading={titled ? 'content' : undefined} unsaved={unsaved} {...bar}>
      {isReading ? null : <NavAction {...first} />}
      <NavSection>
        {isReading ? <NavItem {...first} /> : null}
        <NavItem label={t('nav.overview')} icon="board" to="/" active={at === 'overview'} />
        <NavItem label={t('nav.mine')} icon="note" to="/mine" active={at === 'mine'} />
        <NavItem label={t('nav.spaces')} icon="folder" to="/spaces" active={at === 'spaces'} />
        <NavItem label={t('nav.tasks')} icon="checklist" to="/tasks" active={at === 'tasks'} />
      </NavSection>
      <SpaceNav frame={frame} at={at} act={act} typed={typed} onRelocate={relocate.open} onAdd={(parent) => (here ? start(here.id, parent) : undefined)} />
      {children}
      {relocate.dialog}
      {act.message === '' ? null : <Toast message={act.message} {...(act.undo ? { action: t('undo'), onAction: act.undo } : {})} />}
      <Keys onCreate={canCreate ? create : undefined} />
      <CommandPicker
        label={t('page.new.where')}
        open={opened === 'page'}
        placeholder={t('page.new.where')}
        options={writable.map((space) => ({ id: String(space.id), label: named(space.emoji, space.name) }))}
        onChoose={(id) => start(Number(id))}
        onClose={() => open(null)}
      />
      {opened === 'space' ? <NewSpace personal={hasPersonal(frame.spaces)} onClose={() => open(null)} /> : null}
    </Page>
  )
}

export function Loading() {
  return <Text tone="muted">{useT()('loading')}</Text>
}
