import { Tree, useCall, useEffect, useState, useT } from '@a-cloud/ui'
import type { Act } from './act.ts'
import { reaches, type FrameData, type Node } from './types.ts'

const MOST = 2000

export type Typed = { id: number; title: string }
type Props = { frame: FrameData; act: Act; typed?: Typed; onAdd: (parent: number) => void }

export function joined(tree: Node[], loaded: Node[]): Node[] {
  const held = new Set(tree.map((node) => node.id))
  return [...tree, ...loaded.filter((node) => !held.has(node.id))].slice(0, MOST)
}

export function PageTree({ frame, act, typed, onAdd }: Props) {
  const t = useT()
  const call = useCall()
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
      }))}
      onLoad={(key) => void load(key)}
      onMove={writable ? move : undefined}
      onAdd={writable ? (key) => onAdd(Number(key)) : undefined}
    />
  )
}
