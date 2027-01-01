import type { SurfaceArea } from '@a-cloud/ui/surface'

export type Cell = { id: number; file: string; version: string; name: string; media: string; seconds: number; taken: number; favourite: boolean; glance: string }

export type Lens = 'all' | 'favourites' | 'archive' | 'memories' | 'album' | 'person' | 'folder' | 'search' | 'area'

export type Words = Record<
  'video' | 'undated' | 'choose' | 'chooseDay' | 'favourite' | 'unfavourite' | 'archive' | 'unarchive' | 'download' | 'details' | 'close' | 'before' | 'after' | 'cannot' | 'cannotHint' | 'onlySmall' | 'months' | 'larger' | 'smaller' | 'preparing' | 'tooMany' | 'failed' | 'ready' | 'archiveName' | 'gather' | 'drop' | 'notHere' | 'correct' | 'moveFrame' | 'pullFrame' | 'turnLeft' | 'turnRight' | 'free' | 'sameShape' | 'square' | 'save' | 'saving' | 'cancel' | 'crop' | 'light' | 'bright' | 'contrast' | 'colour' | 'warmth' | 'reset',
  string
>

export type Shown = { lens: Lens; editable: boolean; days: number[]; total: number; more: boolean; start: number; cells: Cell[]; whole: number[]; correctable: number[]; words: Words }

export type Area = SurfaceArea<Shown>

export const keyOf = ({ id, version }: Cell): string => `${id}.${version}`

export const isVideo = ({ media }: Cell): boolean => media.startsWith('video/')

export const endingOf = ({ name }: Cell): string => name.slice(name.lastIndexOf('.') + 1).toUpperCase().slice(0, 5)

export function make<Name extends keyof HTMLElementTagNameMap>(name: Name, className: string, ...inside: (Node | string)[]): HTMLElementTagNameMap[Name] {
  const made = document.createElement(name)
  made.className = className
  made.append(...inside)
  return made
}
