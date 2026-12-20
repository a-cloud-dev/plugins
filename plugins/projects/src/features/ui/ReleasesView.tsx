import { useState } from 'react'
import type { ReleaseView } from '@/types/api'
import { Button } from '@/ui/Button'
import { Empty } from '@/ui/Empty'
import { Switch } from '@/ui/Fields'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { Item, List } from '@/ui/List'
import { StatusChip } from '@/ui/kit'
import { cn } from '@/ui/cn'
import { projectsApi } from '../data/projectsApi'
import { act } from '../model/act'
import { goTo, withParam } from '../model/nav'
import { mayAdminister } from '../model/meta'
import { useScope } from '../state/context'
import { ReleaseDialog } from './ReleaseDialog'
import { EllipsisVerticalIcon, PackageIcon, PlusIcon, Trash2Icon } from 'lucide-react'
import { IconButton } from '@/ui/Button'

type Editing = { release: ReleaseView | null } | null

export function ReleasesView({ releases }: { releases: ReleaseView[] }) {
  const { t, project } = useScope()
  const [editing, setEditing] = useState<Editing>(null)
  const [archived, setArchived] = useState(false)
  const admin = mayAdminister(project.role)
  const visible = releases.filter((release) => archived || !release.archived)
  const change = (body: Parameters<typeof projectsApi.configure>[1]) => void act(() => projectsApi.configure(project.id, body))
  const entries = (release: ReleaseView): MenuEntry[] => [
    { id: 'edit', label: t('prj.release.edit'), onSelect: () => setEditing({ release }) },
    { id: 'release', label: release.released ? t('prj.version.unrelease') : t('prj.version.release'), onSelect: () => change({ action: 'releaseVersion', id: release.id, released: !release.released }) },
    { id: 'archive', label: release.archived ? t('prj.release.unarchive') : t('prj.release.archive'), onSelect: () => change({ action: 'archiveVersion', id: release.id, archived: !release.archived }) },
    { id: 'delete', label: t('prj.delete'), icon: Trash2Icon, danger: true, onSelect: () => change({ action: 'deleteVersion', id: release.id }) },
  ]
  const issuesUrl = (release: ReleaseView) => withParam(`/projects/${project.key}/issues`, 'q', `fixVersion = "${release.name.replaceAll('"', '')}"`)
  const create = admin ? <Button variant="filled" compact icon={PlusIcon} onClick={() => setEditing({ release: null })}>{t('prj.release.new')}</Button> : null
  return (
    <div className="grid gap-4 px-4 md:px-6 py-4">
      <div className="flex items-center gap-3">
        <span className="flex-1" />
        <span className="flex items-center gap-2 text-sm text-muted-foreground">
          <Switch label={t('prj.release.showArchived')} checked={archived} onChange={setArchived} />
          <span className="hidden sm:inline">{t('prj.release.showArchived')}</span>
        </span>
        {create}
      </div>
      {visible.length === 0 ? <Empty icon={PackageIcon} title={t('prj.release.empty')} body={t('prj.release.emptyBody')} action={create ?? undefined} /> : (
        <List label={t('prj.tab.releases')}>
          {visible.map((release) => (
            <Item key={release.id} className={cn('min-h-16 flex-wrap py-2 sm:flex-nowrap', release.archived && 'text-muted-foreground')}>
              <a href={issuesUrl(release)} onClick={(event) => { event.preventDefault(); goTo(issuesUrl(release)) }} className="min-w-0 basis-full text-foreground no-underline sm:flex-1 sm:basis-0">
                <span className="block truncate font-medium">{release.name}</span>
                <span className="block truncate text-sm text-muted-foreground">{release.description || (release.releaseDate ? t('prj.release.due', { date: release.releaseDate }) : t('prj.release.issues'))}</span>
              </a>
              <span className="flex w-24 shrink-0 flex-col gap-1 sm:w-48">
                <span className="h-1.5 rounded-sm bg-muted"><span className="block h-1.5 rounded-sm bg-signal-green" style={{ width: `${release.total === 0 ? 0 : (release.done / release.total) * 100}%` }} /></span>
                <span className="text-xs text-muted-foreground">{t('prj.release.progress', { done: release.done, total: release.total })}</span>
              </span>
              <StatusChip label={release.archived ? t('prj.release.archived') : release.released ? t('prj.release.released') : t('prj.release.unreleased')} signal={release.released ? 'green' : 'gray'} />
              {admin ? <Menu trigger={<IconButton small icon={EllipsisVerticalIcon} label={t('prj.more')} />} entries={entries(release)} align="end" /> : null}
            </Item>
          ))}
        </List>
      )}
      {editing ? <ReleaseDialog release={editing.release} onClose={() => setEditing(null)} /> : null}
    </div>
  )
}
