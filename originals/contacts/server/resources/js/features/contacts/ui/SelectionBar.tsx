import { PageTitle } from '@/ui/AppHeader'
import { Button, IconButton } from '@/ui/Button'
import { Menu, type MenuEntry } from '@/ui/Menu'
import type { ReactNode } from 'react'
import { useContactsT } from '../messages'
import type { LucideIcon } from '@/ui/Icon'
import { DownloadIcon, MergeIcon, TagIcon, Trash2Icon, XIcon } from 'lucide-react'

type Props = {
  count: number
  total: number
  labelEntries: MenuEntry[]
  canMerge: boolean
  canWrite: boolean
  onClear: () => void
  onSelectAll: () => void
  onExport: () => void
  onMerge: () => void
  onDelete: () => void
}

function BarButton({ icon, label, onClick }: { icon: LucideIcon; label: string; onClick: () => void }) {
  return (
    <>
      <span className="md:hidden">
        <IconButton small icon={icon} label={label} onClick={onClick} />
      </span>
      <span className="hidden md:inline-flex">
        <Button variant="outlined" icon={icon} onClick={onClick}>{label}</Button>
      </span>
    </>
  )
}

function Responsive({ phone, wide }: { phone: ReactNode; wide: ReactNode }) {
  return (
    <>
      <span className="md:hidden">{phone}</span>
      <span className="hidden md:inline-flex">{wide}</span>
    </>
  )
}

export function SelectionBar({ count, total, labelEntries, canMerge, canWrite, onClear, onSelectAll, onExport, onMerge, onDelete }: Props) {
  const t = useContactsT()
  return (
    <div role="toolbar" aria-label={t('con.selection.bar')} className="sticky top-0 z-10 flex h-toolbar shrink-0 items-center gap-1 border-b border-border bg-selected px-4 md:gap-2 md:px-6">
      <IconButton small icon={XIcon} label={t('con.selection.clear')} onClick={onClear} />
      <PageTitle size="base" live className="whitespace-nowrap">
        {t.plural('con.selection.count', count)}
      </PageTitle>
      {count < total ? (
        <Button variant="text" compact className="whitespace-nowrap" onClick={onSelectAll}>
          {t('con.selection.all', { n: total })}
        </Button>
      ) : null}
      <div className="ml-auto flex items-center gap-1">
        {canWrite ? (
          <Responsive
            phone={<Menu align="end" trigger={<IconButton small icon={TagIcon} label={t('con.labels.manage')} />} entries={labelEntries} />}
            wide={<Menu align="end" trigger={<Button variant="outlined" icon={TagIcon}>{t('con.labels.manage')}</Button>} entries={labelEntries} />}
          />
        ) : null}
        {canMerge ? <BarButton icon={MergeIcon} label={t('con.merge.selected')} onClick={onMerge} /> : null}
        <BarButton icon={DownloadIcon} label={t('con.export.selected')} onClick={onExport} />
        {canWrite ? <BarButton icon={Trash2Icon} label={t('con.delete')} onClick={onDelete} /> : null}
      </div>
    </div>
  )
}
