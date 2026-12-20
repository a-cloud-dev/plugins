import { useState } from 'react'
import { router } from '@inertiajs/react'
import type { IssueFilterView, ProjectConfigView } from '@/types/api'
import { Button, IconButton } from '@/ui/Button'
import { Menu } from '@/ui/Menu'
import type { LucideIcon } from '@/ui/Icon'
import { download } from '@/ui/hooks/download'
import { useMediaQuery } from '@/ui/hooks/useMediaQuery'
import { SearchField, TagChip } from '@/ui/kit'
import { notify } from '@/ui/hooks/snackbar'
import { projectsApi } from '../data/projectsApi'
import { useProjectsT } from '../messages'
import { act } from '../model/act'
import { withParam } from '../model/nav'
import { suggest } from '../model/suggest'
import { FilterDialog } from './FilterDialog'
import { ShareFilterDialog } from './ShareFilterDialog'
import { DownloadIcon, EllipsisVerticalIcon, Trash2Icon } from 'lucide-react'

type Action = { id: string; label: string; icon?: LucideIcon; href?: string; run?: () => void }

type Props = { url: string; query: string; error: string | null; total: number; filters: IssueFilterView[]; config?: ProjectConfigView }

export function QueryBar({ url, query, error, total, filters, config }: Props) {
  const t = useProjectsT()
  const [dialog, setDialog] = useState<'save' | 'rename' | 'share' | null>(null)
  const [typed, setTyped] = useState<{ base: string; text: string } | null>(null)
  const value = typed && typed.base === query ? typed.text : query
  const hints = suggest(value, config)
  const wide = useMediaQuery('(min-width: 640px)')
  const saved = filters.find((filter) => filter.query === query)
  const run = (q: string) => router.visit(withParam(withParam(url, 'q', q || null), 'offset', null), { preserveState: true, preserveScroll: true, replace: true })
  const exportUrl = `/projects/export?q=${encodeURIComponent(query)}`
  const mine = saved?.mine ? saved : null
  const actions: Action[] = [
    { id: 'export', label: t('prj.export.action'), icon: DownloadIcon, href: exportUrl },
    ...(query && !saved ? [{ id: 'save', label: t('prj.filter.save'), run: () => setDialog('save') }] : []),
    ...(mine ? [{ id: 'rename', label: t('prj.filter.renameAction'), run: () => setDialog('rename') }, { id: 'share', label: t('prj.filter.shareAction'), run: () => setDialog('share') }, { id: 'delete', label: t('prj.filter.delete'), icon: Trash2Icon, run: () => void act(() => projectsApi.deleteFilter(mine.id).then(() => notify(t('prj.filter.deleted')))) }] : []),
  ]
  return (
    <div className="grid gap-1">
      <div className="flex flex-wrap items-center gap-3">
        <div className="flex-1 sm:max-w-180">
          <SearchField label={t('prj.query.label')} placeholder={t('prj.query.placeholder')} value={value} onChange={(text) => setTyped({ base: query, text })} onSubmit={() => run(value)} inputProps={{ autoFocus: query === '' && url.includes('/search'), spellCheck: false, 'aria-invalid': error ? true : undefined }} />
        </div>
        <span className="text-sm text-muted-foreground">{t.plural('prj.query.results', total)}</span>
        {wide ? actions.map((action) => (
          <Button key={action.id} variant={action.id === 'save' ? 'outlined' : 'quiet'} compact icon={action.icon} href={action.href} download={action.href ? true : undefined} onClick={action.run}>{action.label}</Button>
        )) : actions.length > 0 ? <Menu trigger={<IconButton icon={EllipsisVerticalIcon} label={t('prj.more')} />} entries={actions.map((action) => ({ id: action.id, label: action.label, icon: action.icon, danger: action.id === 'delete', onSelect: action.href ? () => download(action.href ?? '') : action.run }))} align="end" /> : null}
      </div>
      {hints.length > 0 ? <div className="flex flex-wrap gap-1" aria-label={t('prj.query.suggestions')}>{hints.map((hint) => <TagChip key={hint.text} label={hint.label} onClick={() => setTyped({ base: query, text: hint.text })} />)}</div> : null}
      {error ? <p role="alert" className="text-sm text-destructive">{error}</p> : null}
      {dialog === 'save' ? <FilterDialog query={query} onClose={() => setDialog(null)} /> : null}
      {dialog === 'rename' && saved ? <FilterDialog query={query} filter={saved} onClose={() => setDialog(null)} /> : null}
      {dialog === 'share' && saved ? <ShareFilterDialog filter={saved} onClose={() => setDialog(null)} /> : null}
    </div>
  )
}
