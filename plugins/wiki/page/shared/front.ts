import type { Node } from './types.ts'

export type Move = { key: string; parent: string | null; before: string | null }

export function front(nodes: Node[], home: number | null): Node[] {
  const isRoot = nodes.some((node) => node.id === home && node.parent === null)
  if (!isRoot) return nodes
  return nodes.map((node) => {
    if (node.id === home) return { ...node, children: false }
    return node.parent === home ? { ...node, parent: null } : node
  })
}

export function placed(nodes: Node[], home: number | null, { key, parent, before }: Move): { parent: number | null; before: number | null } {
  if (parent !== null || Number(key) === home) return { parent: parent === null ? null : Number(parent), before: before === null ? null : Number(before) }
  const tops = front(nodes, home).filter((node) => node.parent === null && node.id !== Number(key))
  const beside = before === null ? tops.at(-1)?.id : Number(before)
  const real = nodes.find((node) => node.id === beside)
  const under = real?.id === home && before === null ? home : (real?.parent ?? null)
  return { parent: under, before: before === null ? null : Number(before) }
}
