import { Hotkey, NavAction, NavItem, NavSection, Page, Text, Toast, useState, useT, useVisit } from '@a-cloud/ui'
import { NewPage } from '../dialogs/NewPage.tsx'
import { NewSpace } from '../dialogs/NewSpace.tsx'
import { Shortcuts } from '../dialogs/Shortcuts.tsx'
import type { Act } from './act.ts'
import { named } from './format.ts'
import { reaches, type FrameData, type TreeRow } from './types.ts'

type Place = 'overview' | 'spaces' | 'search' | 'pages' | 'trash' | 'settings' | 'page'
type Opened = 'page' | 'space' | 'keys' | null
type Props = { title: string; lead?: string; frame: FrameData; at: Place; act: Act; quiet?: boolean; children?: Parameters<typeof Page>[0]['children'] }

const INDENT = '\u2003'

function branch(row: TreeRow, untitled: string): string {
  const sign = row.children ? (row.open ? '▾' : '▸') : '•'
  return `${INDENT.repeat(Math.min(row.depth, 6))}${sign} ${named(row.emoji, row.title || untitled)}`
}

function SpaceNav({ frame, at, onAdd }: { frame: FrameData; at: Place; onAdd?: () => void }) {
  const t = useT()
  const { space, tree, page } = frame
  if (!space) return null
  const base = `/spaces/${space.key}`
  return (
    <>
      <NavSection title={named(space.emoji, space.name)}>
        <NavItem label={t('nav.all')} icon="list" to={`${base}/pages`} active={at === 'pages'} />
        {reaches(space.role, 'edit') ? <NavItem label={t('space.trash')} icon="trash" to={`${base}/trash`} active={at === 'trash'} /> : null}
        {reaches(space.role, 'admin') ? <NavItem label={t('space.settings')} icon="settings" to={`${base}/settings`} active={at === 'settings'} /> : null}
      </NavSection>
      {tree.length > 0 ? (
        <NavSection title={t('nav.pages')} action={onAdd ? t('page.new') : undefined} onAction={onAdd}>
          {tree.map((row) => (
            <NavItem key={row.id} label={branch(row, t('untitled'))} icon="note" to={`/pages/${row.id}`} active={row.id === page} />
          ))}
        </NavSection>
      ) : null}
    </>
  )
}

function Keys({ onOpen, canCreate }: { onOpen: (what: Opened) => void; canCreate: boolean }) {
  const t = useT()
  const visit = useVisit()
  return (
    <>
      <Hotkey keys="/" label={t('nav.search')} onPress={() => void visit('get', '/search')} />
      <Hotkey keys="g d" label={t('nav.overview')} onPress={() => void visit('get', '/')} />
      <Hotkey keys="g s" label={t('nav.spaces')} onPress={() => void visit('get', '/spaces')} />
      <Hotkey keys="?" label={t('keys.title')} onPress={() => onOpen('keys')} />
      {canCreate ? <Hotkey keys="c" label={t('page.new')} onPress={() => onOpen('page')} /> : null}
    </>
  )
}

export function Frame({ title, lead, frame, at, act, quiet = false, children }: Props) {
  const t = useT()
  const [opened, open] = useState<Opened>(null)
  const writable = frame.spaces.filter((space) => reaches(space.role, 'edit'))
  const here = frame.space && !frame.space.archived && reaches(frame.space.role, 'edit') ? frame.space : null
  const canCreate = writable.length > 0
  const settings = reaches(frame.space?.role, 'admin') ? `/spaces/${frame.space?.key}/settings` : undefined
  const primary = canCreate ? t('page.new') : t('space.new')
  return (
    <Page title={title} lead={lead} settings={settings}>
      {quiet ? null : <NavAction label={primary} icon="plus" onPress={() => open(canCreate ? 'page' : 'space')} />}
      <NavSection>
        <NavItem label={t('nav.overview')} icon="app" to="/" active={at === 'overview'} />
        <NavItem label={t('nav.spaces')} icon="folder" to="/spaces" active={at === 'spaces'} />
        <NavItem label={t('nav.search')} icon="search" to="/search" active={at === 'search'} />
      </NavSection>
      <SpaceNav frame={frame} at={at} onAdd={here && !quiet ? () => open('page') : undefined} />
      {children}
      {act.message === '' ? null : <Toast message={act.message} />}
      {quiet ? null : <Keys onOpen={open} canCreate={canCreate} />}
      {opened === 'page' ? <NewPage spaces={writable} space={here ?? writable[0]} parent={here ? frame.page : null} onClose={() => open(null)} /> : null}
      {opened === 'space' ? <NewSpace onClose={() => open(null)} /> : null}
      {opened === 'keys' ? <Shortcuts onClose={() => open(null)} /> : null}
    </Page>
  )
}

export function Loading() {
  return <Text tone="muted">{useT()('loading')}</Text>
}
