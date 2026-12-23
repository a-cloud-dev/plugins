import type { Bytes } from './model.ts'
import type { Session } from './session.ts'

const SCALE = 150 / 72
export const MOST_PICTURES = 200

export async function pagePictures(session: Session, stem: string, told: (page: number) => void): Promise<{ name: string; bytes: Bytes }[]> {
  const { pages, state } = session.store.get().view
  if (state && !state.allows.copy) {
    session.refuse('not_permitted')
    return []
  }
  const made: { name: string; bytes: Bytes }[] = []
  const digits = String(pages.length).length
  for (const page of pages.keys()) {
    told(page + 1)
    const picture = await session.pictureOf(page, SCALE)
    if (!picture) return []
    const canvas = document.createElement('canvas')
    canvas.width = picture.width
    canvas.height = picture.height
    canvas.getContext('2d')?.drawImage(picture, 0, 0)
    picture.close()
    const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, 'image/png'))
    if (!blob) return []
    made.push({ name: `${stem} ${String(page + 1).padStart(digits, '0')}.png`, bytes: new Uint8Array(await blob.arrayBuffer()) })
  }
  return made
}
