import { Tree, useCall, useEffect, useState, useT, useVisit } from '@a-cloud/ui'
import { Relocate } from '../dialogs/Relocate.tsx'
import type { Act } from './act.ts'
import { reaches, type FrameData, type Node } from './types.ts'

const MOST = 2000

export type Typed = { id: number; title: string }
type Relocated = { kind: 'move' | 'copy'; page: number } | null
type Props = { frame: FrameData; act: Act; typed?: Typed; onAdd: (parent: number) => void; onRelocate: (target: Relocated) => void }

export function useRelocate(frame: FrameData, act: Act) {
  const [target, setTarget] = useState<Relocated>(null)
  const writable = frame.spaces.filter((space) => reaches(space.role, 'edit'))
  const space = writable.find((one) => one.id === frame.space?.id) ?? writable[0]
  const dialog = target && space ? <Relocate kind={target.kind} page={target.page} space={space} spaces={writable} act={act} onClose={() => setTarget(null)} /> : null
  return { dialog, open: setTarget }
}

function entries(t: (key: string) => string) {
  return [
    { id: 'edit', label: t('page.edit'), icon: 'edit' as const },
    { id: 'move', label: t('page.move'), icon: 'open' as const },
    { id: 'copy', label: t('page.copy'), icon: 'copy' as const },
    { id: 'archived', label: t('page.archive'), icon: 'package' as const },
    { id: 'trashed', label: t('page.trash'), icon: 'trash' as const, danger: true },
  ]
}

export function joined(tree: Node[], loaded: Node[]): Node[] {
  const held = new Set(tree.map((node) => node.id))
  return [...tree, ...loaded.filter((node) => !held.has(node.id))].slice(0, MOST)
}

export function PageTree({ frame, act, typed, onAdd, onRelocate }: Props) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const [loaded, setLoaded] = useState<Node[]>([])
  useEffect(() => setLoaded([]), [frame.tree])
  const { space } = frame
  if (!space) return null
  const writable = reaches(space.role, 'edit') && !space.archived
  const load = async (key: string) => {
    const { data } = await call('put', `/pages/${key}/open`)
    if (data === undefined) act.say(t('load.failed'))
    else setLoaded((held) => joined(held, data as Node[]))
  }
  const move = (to: { key: string; parent: string | null; before: string | null }) =>
    void act.run('post', `/pages/${to.key}/move`, { space: space.id, parent: to.parent === null ? null : Number(to.parent), before: to.before === null ? null : Number(to.before) })
  const choose = ({ key, action }: { key: string; action: string }) => {
    if (action === 'edit') void visit('get', `/pages/${key}/edit`)
    else if (action === 'move' || action === 'copy') onRelocate({ kind: action, page: Number(key) })
    else void act.run('put', `/pages/${key}/state`, { state: action })
  }
  return (
    <Tree
      label={t('nav.pages')}
      current={frame.page === null ? undefined : String(frame.page)}
      nodes={joined(frame.tree, loaded).map((node) => ({
        key: String(node.id),
        parent: node.parent === null ? undefined : String(node.parent),
        title: typed?.id === node.id ? typed.title : node.title,
        mark: node.emoji === '' ? undefined : node.emoji,
        icon: 'note' as const,
        children: node.children,
        muted: !node.published,
        to: `/pages/${node.id}`,
        actions: writable ? entries(t) : undefined,
      }))}
      onAction={choose}
      onLoad={(key) => void load(key)}
      onMove={writable ? move : undefined}
      onAdd={writable ? (key) => onAdd(Number(key)) : undefined}
    />
  )
}
