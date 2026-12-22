import { CommandPicker, Hotkey, NavAction, NavItem, NavSection, Page, Text, Toast, useState, useT, useVisit } from '@a-cloud/ui'
import { NewSpace } from '../dialogs/NewSpace.tsx'
import type { Act } from './act.ts'
import { named } from './format.ts'
import { reaches, type FrameData, type TreeRow } from './types.ts'

type Place = 'overview' | 'spaces' | 'search' | 'pages' | 'trash' | 'settings' | 'page'
type Opened = 'page' | 'space' | null
type Props = { title: string; lead?: string; frame: FrameData; at: Place; act: Act; children?: Parameters<typeof Page>[0]['children'] }

const INDENT = '\u2003'

function branch(row: TreeRow, untitled: string): string {
  const sign = row.children ? (row.open ? '▾' : '▸') : INDENT
  return `${INDENT.repeat(Math.min(row.depth, 6))}${sign} ${row.title || untitled}`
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
            <NavItem key={row.id} label={branch(row, t('untitled'))} icon="note" to={`/pages/${row.id}${row.id === page && row.open ? '?fold=true' : ''}`} active={row.id === page} />
          ))}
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
      <Hotkey keys="/" label={t('nav.search')} onPress={() => void visit('get', '/search')} />
      <Hotkey keys="g d" label={t('nav.overview')} onPress={() => void visit('get', '/')} />
      <Hotkey keys="g s" label={t('nav.spaces')} onPress={() => void visit('get', '/spaces')} />
      {onCreate ? <Hotkey keys="c" label={t('page.new')} onPress={onCreate} /> : null}
    </>
  )
}

export function Frame({ title, lead, frame, at, act, children }: Props) {
  const t = useT()
  const [opened, open] = useState<Opened>(null)
  const writable = frame.spaces.filter((space) => reaches(space.role, 'edit'))
  const here = frame.space && !frame.space.archived && reaches(frame.space.role, 'edit') ? frame.space : null
  const canCreate = writable.length > 0
  const start = (space: number) => {
    open(null)
    void act.run('post', '/pages', { space, parent: here?.id === space ? frame.page : null, title: '', template: '' })
  }
  const create = () => {
    const only = here ?? (writable.length === 1 ? writable[0] : undefined)
    if (only) start(only.id)
    else open('page')
  }
  const settings = reaches(frame.space?.role, 'admin') ? `/spaces/${frame.space?.key}/settings` : undefined
  const primary = canCreate ? t('page.new') : t('space.new')
  return (
    <Page title={title} lead={lead} settings={settings}>
      <NavAction label={primary} icon="plus" onPress={() => (canCreate ? create() : open('space'))} />
      <NavSection>
        <NavItem label={t('nav.overview')} icon="board" to="/" active={at === 'overview'} />
        <NavItem label={t('nav.spaces')} icon="folder" to="/spaces" active={at === 'spaces'} />
        <NavItem label={t('nav.search')} icon="search" to="/search" active={at === 'search'} />
      </NavSection>
      <SpaceNav frame={frame} at={at} onAdd={here ? create : undefined} />
      {children}
      {act.message === '' ? null : <Toast message={act.message} />}
      <Keys onCreate={canCreate ? create : undefined} />
      <CommandPicker
        label={t('page.new.where')}
        open={opened === 'page'}
        placeholder={t('page.new.where')}
        options={writable.map((space) => ({ id: String(space.id), label: named(space.emoji, space.name) }))}
        onChoose={(id) => start(Number(id))}
        onClose={() => open(null)}
      />
      {opened === 'space' ? <NewSpace onClose={() => open(null)} /> : null}
    </Page>
  )
}

export function Loading() {
  return <Text tone="muted">{useT()('loading')}</Text>
}
