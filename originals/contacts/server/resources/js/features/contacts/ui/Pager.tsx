import { IconButton } from '@/ui/Button'
import { useContactsT } from '../messages'
import { ChevronLeftIcon, ChevronRightIcon } from 'lucide-react'

type Props = { offset: number; shown: number; total: number; size: number; onPage: (offset: number) => void }

export function Pager({ offset, shown, total, size, onPage }: Props) {
  const t = useContactsT()
  if (total <= size) return null
  return (
    <div className="flex items-center gap-1">
      <span className="mr-1 text-sm text-muted-foreground tabular-nums">{t('con.pager', { from: offset + 1, to: offset + shown, total })}</span>
      <IconButton small icon={ChevronLeftIcon} label={t('con.pager.previous')} disabled={offset === 0} onClick={() => onPage(Math.max(0, offset - size))} />
      <IconButton small icon={ChevronRightIcon} label={t('con.pager.next')} disabled={offset + shown >= total} onClick={() => onPage(offset + size)} />
    </div>
  )
}
