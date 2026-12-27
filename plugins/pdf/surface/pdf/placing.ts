import type { Host } from './host.ts'
import { CSS_SCALE } from './layout.ts'
import type { Box, Bytes, Content, SheetInfo } from './model.ts'

const POINTS_PER_PIXEL = 0.75
const WIDEST = 0.45
const HIGHEST = 0.35

export function areaFor(picture: { width: number; height: number }, sheet: Pick<SheetInfo, 'width' | 'height'>, middle: number): Box {
  const natural = [picture.width * POINTS_PER_PIXEL, picture.height * POINTS_PER_PIXEL] as const
  const by = Math.min(1, (sheet.width * WIDEST) / natural[0], (sheet.height * HIGHEST) / natural[1])
  const [width, height] = [natural[0] * by, natural[1] * by]
  const top = Math.max(0, Math.min(sheet.height - height, middle - height / 2))
  return [(sheet.width - width) / 2, top, width, height]
}

function middleOf(page: number, scale: number): number {
  const seen = document.querySelector('.pages')?.getBoundingClientRect()
  const sheet = document.querySelector(`.sheet[data-page="${page}"]`)?.getBoundingClientRect()
  if (!seen || !sheet) return 0
  return ((Math.max(seen.top, sheet.top) + Math.min(seen.bottom, sheet.bottom)) / 2 - sheet.top) / scale
}

export async function addPicture({ session, frame }: Host, file: { name: string; bytes: Bytes }): Promise<void> {
  const { page, zoom } = frame.get()
  const sheet = session.store.get().view.pages[page]
  const picture = await createImageBitmap(new Blob([file.bytes])).catch(() => null)
  if (!sheet || !picture) return session.refuse('picture')
  const area = areaFor(picture, sheet, middleOf(page, zoom * CSS_SCALE))
  picture.close()
  if (!(await session.act({ on: 'content', do: 'addPicture', page, area, name: file.name }, file.bytes))?.changed) return
  const found = await session.ask<Content>({ ask: 'content', page })
  const at = Math.max(-1, ...(found?.pictures.map(({ index }) => index) ?? []))
  frame.set({ tool: 'content', piece: at < 0 ? null : { page, kind: 'picture', at } })
}
