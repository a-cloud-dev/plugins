import type { Choice, Item } from '../shared/types.ts'

function drawn(seed: number): () => number {
  let state = seed | 0
  return () => {
    state = (Math.imul(state, 1_664_525) + 1_013_904_223) | 0
    return (state >>> 0) / 2 ** 32
  }
}

const seedOf = (text: string): number => [...text].reduce((sum, sign) => (Math.imul(sum, 31) + sign.charCodeAt(0)) | 0, 7)

export function optionsOf(item: Item, mixing: number): Choice[] {
  if (!item.mixed || mixing === 0) return item.options
  const next = drawn(mixing ^ seedOf(item.id))
  return item.options.map((option) => ({ option, at: next() })).sort((one, other) => one.at - other.at).map(({ option }) => option)
}
