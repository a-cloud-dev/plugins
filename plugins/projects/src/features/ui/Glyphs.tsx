import { Avatar } from '@/ui/Avatar'
import { SignalIcon, Tooltip } from '@/ui/kit'
import { cn } from '@/ui/cn'
import type { IssueTypeView } from '@/types/api'
import { useProjectsT } from '../messages'
import { priorityMeta, prioritySignal, typeSignal } from '../model/meta'
import { Icon, type LucideIcon } from '@/ui/Icon'
import { BookmarkIcon, BugIcon, CircleCheckBigIcon, CornerDownRightIcon, FlagIcon, ListChecksIcon, RocketIcon, UserIcon, ZapIcon } from 'lucide-react'

const TYPE_ICONS: Readonly<Record<string, LucideIcon>> = { bolt: ZapIcon, bookmark: BookmarkIcon, task_alt: CircleCheckBigIcon, bug_report: BugIcon, subdirectory_arrow_right: CornerDownRightIcon, flag: FlagIcon, rocket_launch: RocketIcon, checklist: ListChecksIcon }

function typeGlyph(name: string): LucideIcon {
  return Object.hasOwn(TYPE_ICONS, name) ? TYPE_ICONS[name] : CircleCheckBigIcon
}

export function TypeIcon({ type, size = 16 }: { type: IssueTypeView | undefined; size?: number }) {
  return (
    <Tooltip label={type?.name ?? ''}>
      <span className="inline-flex">
        <SignalIcon signal={typeSignal(type)} label={type?.name}>
          <Icon icon={typeGlyph(type?.icon ?? '')} size={size} />
        </SignalIcon>
      </span>
    </Tooltip>
  )
}

export function PriorityIcon({ value, framed }: { value: number; framed?: boolean }) {
  const t = useProjectsT()
  const meta = priorityMeta(value)
  return (
    <Tooltip label={t(meta.key)}>
      <span className={cn('inline-flex shrink-0 items-center justify-center', framed && 'size-5 rounded-sm bg-muted')}>
        <SignalIcon signal={prioritySignal(value)} label={t(meta.key)}>
          <Icon icon={meta.icon} size={framed ? 14 : 16} />
        </SignalIcon>
      </span>
    </Tooltip>
  )
}

export function Person({ name, id, size = 24, showName = false }: { name: string | null; id: number | null; size?: number; showName?: boolean }) {
  const t = useProjectsT()
  const label = name ?? t('prj.unassigned')
  return (
    <span className="inline-flex min-w-0 items-center gap-2">
      {name ? (
        <Avatar name={name} id={id ?? 0} size={size} />
      ) : (
        <span className="inline-flex shrink-0 items-center justify-center rounded-full border border-dashed border-input text-subtle" style={{ width: size, height: size }}>
          <Icon icon={UserIcon} size={Math.max(size - 8, 10)} />
        </span>
      )}
      {showName ? <span className={cn('truncate text-sm', name ? 'text-foreground' : 'text-muted-foreground')}>{label}</span> : null}
    </span>
  )
}

export function IssueKey({ value, resolved }: { value: string; resolved?: boolean }) {
  return <span className={cn('text-xs font-medium whitespace-nowrap text-muted-foreground tabular-nums', resolved && 'line-through')}>{value}</span>
}
