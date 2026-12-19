import { useState } from 'react'
import { usePage } from '@inertiajs/react'
import { useT } from '@/i18n'
import { IconButton } from '@/ui/Button'
import { download } from '@/ui/hooks/download'
import { Menu } from '@/ui/Menu'
import { NavItem } from '@/ui/NavItem'
import { NavSection } from '@/ui/kit'
import type { WikiNode } from '@/types/api'
import { send, visit } from '../data/api'
import { NewPageDialog } from '../dialogs/NewPageDialog'
import { canEdit, useWikiFrame } from '../model/context'
import { SpaceTree } from '../tree/SpaceTree'
import { BellIcon, EllipsisIcon, FileDownIcon, HouseIcon, LayoutGridIcon, PlusIcon, SearchIcon, SettingsIcon, StarIcon, Trash2Icon } from 'lucide-react'

export function WikiNav() {
  const t = useT()
  const { url } = usePage()
  const path = new URL(url, 'http://local').pathname
  const { space, page, tree, crumbs } = useWikiFrame()
  const [creating, setCreating] = useState<{ parent: number | null } | null>(null)
  const writable = canEdit(space?.role) && !space?.archived
  const add = (parent: WikiNode | null) => setCreating({ parent: parent?.id ?? null })
  return (
    <nav aria-label={t('wiki.nav.label')} className="flex min-h-0 flex-1 flex-col">
      <NavSection>
        <NavItem href="/wiki" icon={HouseIcon} label={t('wiki.nav.overview')} active={path === '/wiki'} />
        <NavItem href="/wiki/spaces" icon={LayoutGridIcon} label={t('wiki.nav.spaces')} active={path === '/wiki/spaces'} />
        <NavItem href="/wiki/search" icon={SearchIcon} label={t('wiki.nav.search')} active={path === '/wiki/search'} />
      </NavSection>
      {space ? (
        <NavSection title={t('wiki.nav.space')}>
          <NavItem
            href={space.homePageId ? `/wiki/pages/${space.homePageId}` : '/wiki/spaces'}
            icon={<span aria-hidden className="w-4 shrink-0 text-center text-base leading-none">{space.emoji || '📚'}</span>}
            label={space.name}
            active={false}
            trailing={
              <Menu
                align="end"
                trigger={<IconButton small icon={EllipsisIcon} label={t('wiki.space.menu')} />}
                entries={[
                  ...(writable ? [{ id: 'new', label: t('wiki.page.new'), icon: PlusIcon, onSelect: () => add(null) }] : []),
                  { id: 'star', label: space.starred ? t('wiki.space.unstar') : t('wiki.space.star'), icon: StarIcon, onSelect: () => send('put', `/wiki/spaces/${space.id}/star`, { on: !space.starred, emoji: null }) },
                  { id: 'watch', label: space.watching ? t('wiki.space.unwatch') : t('wiki.space.watch'), icon: BellIcon, onSelect: () => send('put', `/wiki/spaces/${space.id}/watch`, { on: !space.watching, emoji: null }) },
                  { id: 'export', label: t('wiki.space.export'), icon: FileDownIcon, onSelect: () => download(`/wiki/spaces/${space.id}/export.pdf`) },
                  { id: 'trash', label: t('wiki.space.trash'), icon: Trash2Icon, onSelect: () => visit(`/wiki/spaces/${space.key}/trash`) },
                  ...(space.role === 'admin' ? [{ id: 'settings', label: t('wiki.space.settings'), icon: SettingsIcon, onSelect: () => visit(`/wiki/spaces/${space.key}/settings`) }] : []),
                ]}
              />
            }
          />
        </NavSection>
      ) : null}
      {space ? (
        <NavSection title={t('wiki.nav.pages')} action={writable ? <IconButton small icon={PlusIcon} label={t('wiki.page.new')} onClick={() => add(null)} /> : undefined}>
          <SpaceTree key={space.id} space={space} initial={tree} crumbs={crumbs} currentId={page?.id ?? null} writable={writable} onAdd={add} />
        </NavSection>
      ) : null}
      {space && creating ? <NewPageDialog space={space} parent={creating.parent} onClose={() => setCreating(null)} /> : null}
    </nav>
  )
}
