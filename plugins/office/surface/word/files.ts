import type { WordSession } from './session.ts'

export async function base64(file: Blob): Promise<string> {
  const bytes = new Uint8Array(await file.arrayBuffer())
  let binary = ''
  for (let at = 0; at < bytes.length; at += 0x8000) binary += String.fromCharCode(...bytes.subarray(at, at + 0x8000))
  return btoa(binary)
}

export async function insertPicture(session: WordSession, file: Blob): Promise<void> {
  await session.run('insert.picture', { data: await base64(file) })
}

export function choosePictures(done: (files: readonly File[]) => void): void {
  const input = document.createElement('input')
  input.type = 'file'
  input.accept = 'image/*'
  input.multiple = true
  input.onchange = () => done([...(input.files ?? [])])
  input.click()
}

const PRINT_SCALE = 200 / 72

export async function printed(session: WordSession): Promise<HTMLElement> {
  const holder = document.createElement('div')
  holder.className = 'printed'
  const { pages } = session.store.get().view
  for (const [page, [width, height]] of pages.entries()) {
    const canvas = document.createElement('canvas')
    canvas.width = Math.round(width * PRINT_SCALE)
    canvas.height = Math.round(height * PRINT_SCALE)
    canvas.style.width = `${width}pt`
    canvas.style.height = `${height}pt`
    const pixels = await session.engine.call<Uint8Array<ArrayBuffer>>('paint', page, new Float32Array([0, 0, width, height]), new Uint32Array([canvas.width, canvas.height]), false)
    canvas.getContext('2d')?.putImageData(new ImageData(new Uint8ClampedArray(pixels.buffer), canvas.width, canvas.height), 0, 0)
    holder.append(canvas)
  }
  const [width, height] = pages[0] ?? [595, 842]
  const style = document.createElement('style')
  style.textContent = `@page { size: ${width}pt ${height}pt; margin: 0; }`
  holder.append(style)
  return holder
}
