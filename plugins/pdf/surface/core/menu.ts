import type { SurfaceAnchor, SurfaceArea, SurfaceEntry } from '@a-cloud/ui/surface'
import type { Speak, Words } from './words.ts'

export type Choice = Omit<Extract<SurfaceEntry, { label: string }>, 'id' | 'label' | 'separator'> & { words: Words; run: () => unknown }
type Asked = { menu: SurfaceArea['menu']; say: Speak; at: SurfaceAnchor; words: Words }

export async function choose({ menu, say, at, words }: Asked, parts: readonly (readonly Choice[])[]): Promise<void> {
  const choices = parts.filter((part) => part.length > 0).flatMap((part, nth) => part.map((choice, place) => ({ ...choice, isApart: nth > 0 && place === 0 })))
  const entries = choices.map(({ words: name, run: _run, isApart, ...entry }, id) => ({ ...entry, id: String(id), label: say(name), ...(isApart ? { separator: true } : {}) }))
  const chosen = await menu(entries, { at, label: say(words) })
  if (chosen !== null) await choices[Number(chosen)]?.run()
}
