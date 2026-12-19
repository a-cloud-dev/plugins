import { useReducer, useState } from 'react'
import { beginEntryDrag, draggedIds, endEntryDrag } from '@/ui/hooks/dnd'
import type { WikiNode, WikiSpaceView } from '@/types/api'
import { send, wikiApi } from '../data/api'
import { useStoredValue, writeStored } from '@/ui/hooks/useStoredValue'
import { closeFold, descendantOf, groupNodes, mergeGroups, openFold, parseFolds, type Folds, type Groups } from '../model/tree'
import { TreeRow, type TreeContext, type Zone } from './TreeRow'

type Props = { space: WikiSpaceView; initial: readonly WikiNode[]; crumbs: readonly WikiNode[]; currentId: number | null; writable: boolean; onAdd: (parent: WikiNode | null) => void }

type State = { loaded: Groups }
type Action = { kind: 'loaded'; id: number; nodes: WikiNode[] } | { kind: 'reset' }

const START: State = { loaded: new Map() }

function reduce(state: State, action: Action): State {
  return action.kind === 'loaded' ? { loaded: new Map(state.loaded).set(action.id, action.nodes) } : { loaded: new Map() }
}

function placement(groups: Groups, target: WikiNode, zone: Zone): { parentId: number | null; beforeId: number | null } {
  if (zone === 'inside') return { parentId: target.id, beforeId: null }
  if (zone === 'before') return { parentId: target.parentId, beforeId: target.id }
  const siblings = groups.get(target.parentId) ?? []
  const next = siblings[siblings.findIndex((sibling) => sibling.id === target.id) + 1]
  return { parentId: target.parentId, beforeId: next?.id ?? null }
}

export function SpaceTree({ space, initial, crumbs, currentId, writable, onAdd }: Props) {
  const [state, dispatch] = useReducer(reduce, START)
  const [hover, setHover] = useState<TreeContext['hover']>(null)
  const groups = mergeGroups(state.loaded, groupNodes(initial))
  const key = `wiki.tree.${space.id}`
  const folds = parseFolds(useStoredValue(key, ''))
  const remember = (next: Folds) => writeStored(key, JSON.stringify(next))
  const forced = [...crumbs.map((node) => node.id), ...(currentId === null ? [] : [currentId])]
  const shown = new Set([...folds.open, ...forced].filter((id) => !folds.closed.includes(id)))
  const drop = (target: WikiNode, zone: Zone) => {
    const id = draggedIds()[0]
    endEntryDrag()
    setHover(null)
    if (id === undefined || id === target.id || descendantOf(groups, target.id, id)) return
    const where = placement(groups, target, zone)
    if (where.parentId !== null) remember(openFold(folds, where.parentId))
    send('post', `/wiki/pages/${id}/move`, { spaceId: space.id, ...where }, { onSuccess: () => dispatch({ kind: 'reset' }) })
  }
  const ctx: TreeContext = {
    groups,
    shown,
    currentId,
    writable,
    hover,
    toggle: (id) => remember(shown.has(id) ? closeFold(folds, id) : openFold(folds, id)),
    load: (id) => void wikiApi.children(space.id, id).then((nodes) => dispatch({ kind: 'loaded', id, nodes })),
    add: onAdd,
    hoverOn: setHover,
    drop,
    dragStart: (event, node) => beginEntryDrag(event, [node.id], node.title),
  }
  return (
    <ul data-keynav aria-label={space.name} onDragEnd={() => setHover(null)} className="m-0 flex list-none flex-col gap-px p-0 pb-2">
      {(groups.get(null) ?? []).map((node) => (
        <TreeRow key={node.id} node={node} depth={0} ctx={ctx} />
      ))}
    </ul>
  )
}
