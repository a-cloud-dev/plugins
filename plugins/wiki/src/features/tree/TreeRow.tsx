import type { DragEvent } from 'react'
import { Link } from '@inertiajs/react'
import { useT } from '@/i18n'
import { IconButton } from '@/ui/Button'
import { navItemClass } from '@/ui/NavItem'
import { cn } from '@/ui/cn'
import { useLoadOnChange } from '@/ui/hooks/useLoadOnChange'
import type { WikiNode } from '@/types/api'
import type { Groups } from '../model/tree'
import { ChevronRightIcon, PlusIcon } from 'lucide-react'

export type Zone = 'before' | 'inside' | 'after'

export type TreeContext = {
  groups: Groups
  shown: ReadonlySet<number>
  currentId: number | null
  writable: boolean
  hover: { id: number; zone: Zone } | null
  toggle: (id: number) => void
  load: (id: number) => void
  add: (parent: WikiNode) => void
  hoverOn: (target: { id: number; zone: Zone } | null) => void
  drop: (target: WikiNode, zone: Zone) => void
  dragStart: (event: DragEvent, node: WikiNode) => void
}

function zoneOf(event: DragEvent<HTMLElement>): Zone {
  const box = event.currentTarget.getBoundingClientRect()
  const ratio = (event.clientY - box.top) / Math.max(1, box.height)
  return ratio < 0.25 ? 'before' : ratio > 0.75 ? 'after' : 'inside'
}

const ZONE_CLASS: Record<Zone, string> = {
  inside: 'rounded-md ring-2 ring-primary',
  before: 'before:absolute before:inset-x-0 before:top-0 before:z-10 before:h-0.5 before:bg-primary',
  after: 'after:absolute after:inset-x-0 after:bottom-0 after:z-10 after:h-0.5 after:bg-primary',
}

export function TreeRow({ node, depth, ctx }: { node: WikiNode; depth: number; ctx: TreeContext }) {
  const t = useT()
  const open = ctx.shown.has(node.id)
  const children = ctx.groups.get(node.id)
  useLoadOnChange(`${node.id}:${open}:${children === undefined}`, () => {
    if (open && node.hasChildren && children === undefined) ctx.load(node.id)
  })
  const active = ctx.currentId === node.id
  const over = ctx.hover?.id === node.id ? ctx.hover.zone : undefined
  return (
    <li>
      <div className={cn('group/row relative', over && ZONE_CLASS[over])}>
        <Link
          href={`/wiki/pages/${node.id}`}
          aria-current={active ? 'page' : undefined}
          draggable={ctx.writable}
          onDragStart={(event) => ctx.dragStart(event, node)}
          onDragOver={(event) => {
            if (!ctx.writable) return
            event.preventDefault()
            ctx.hoverOn({ id: node.id, zone: zoneOf(event) })
          }}
          onDragLeave={() => ctx.hoverOn(null)}
          onDrop={(event) => {
            event.preventDefault()
            ctx.drop(node, zoneOf(event))
          }}
          className={cn(navItemClass, 'gap-1', ctx.writable && 'pr-8')}
          style={{ paddingLeft: 4 + depth * 12 }}
        >
          <span className="inline-flex size-5 shrink-0 items-center justify-center">
            {node.hasChildren ? (
              <IconButton
                small
                tip={false}
                icon={ChevronRightIcon}
                label={open ? t('wiki.tree.collapse') : t('wiki.tree.expand')}
                aria-expanded={open}
                className={cn('size-5 text-subtle transition-transform duration-100', open && 'rotate-90')}
                onClick={(event) => {
                  event.preventDefault()
                  event.stopPropagation()
                  ctx.toggle(node.id)
                }}
              />
            ) : null}
          </span>
          <span aria-hidden className="w-4 shrink-0 text-center text-base leading-none">
            {node.emoji || ''}
          </span>
          <span className={cn('flex-1 truncate', !node.published && 'text-subtle italic')}>{node.title || t('wiki.untitled')}</span>
        </Link>
        {ctx.writable ? (
          <span className="absolute top-1/2 right-0.5 -translate-y-1/2 md:opacity-0 md:group-focus-within/row:opacity-100 md:group-hover/row:opacity-100">
            <IconButton small icon={PlusIcon} label={t('wiki.tree.addChild')} onClick={() => ctx.add(node)} />
          </span>
        ) : null}
      </div>
      {open && children ? (
        <ul className="m-0 flex list-none flex-col gap-px p-0">
          {children.map((child) => (
            <TreeRow key={child.id} node={child} depth={depth + 1} ctx={ctx} />
          ))}
        </ul>
      ) : null}
    </li>
  )
}
