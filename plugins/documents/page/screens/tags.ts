import type { Named, Shelf } from '../generated.ts'

export const COLOURS = ['blue', 'teal', 'green', 'amber', 'orange', 'red', 'pink', 'violet', 'indigo', 'gray'] as const
export type Colour = (typeof COLOURS)[number]

export const HEXES: Record<Colour, string> = { gray: '#6b7280', blue: '#427bfa', teal: '#0f9f93', green: '#2f9e44', amber: '#c98a04', orange: '#e8710a', red: '#d9363e', pink: '#d6408f', violet: '#7c5cdb', indigo: '#4f5bd5' }

export const colourOf = (tag: Named | undefined): Colour => COLOURS.find((one) => one === tag?.colour) ?? 'gray'

export const signalOf = ({ tags }: Pick<Shelf, 'tags'>, id: number): Colour => colourOf(tags.find((tag) => tag.id === id))

export type Branch = { tag: Named; depth: number; root: number }

export const treeOf = (tags: Named[]): Branch[] => {
  const known = new Set(tags.map(({ id }) => id))
  const below = (parent: number | null, depth: number, root: number | null): Branch[] =>
    tags
      .filter((tag) => (parent === null ? tag.parent === null || !known.has(tag.parent) : tag.parent === parent))
      .flatMap((tag) => [{ tag, depth, root: root ?? tag.id }, ...below(tag.id, depth + 1, root ?? tag.id)])
  return below(null, 0, null)
}

export const indented = ({ tag, depth }: Branch): string => `${'\u2003'.repeat(depth)}${tag.name}`

export const innerOf = (tags: Named[], id: number): number[] => {
  const tree = treeOf(tags)
  const at = tree.findIndex(({ tag }) => tag.id === id)
  const depth = tree[at]?.depth ?? 0
  const rest = tree.slice(at + 1)
  const end = rest.findIndex((branch) => branch.depth <= depth)
  return [id, ...(end < 0 ? rest : rest.slice(0, end)).map(({ tag }) => tag.id)]
}
