import { base64 } from '../ui/files.ts'
import { speakerOf } from '../core/words.ts'
import { signPicture, type ChosenSign } from '../ui/SignSheet.tsx'
import type { WordSession } from './session.ts'

const SIGN = 48

export async function insertPicture(session: WordSession, file: Blob): Promise<void> {
  await session.run('insert.picture', { data: await base64(file) })
}

export async function insertChosen(session: WordSession, files: readonly Blob[]): Promise<void> {
  for (const file of files) await insertPicture(session, file)
  if (files.length !== 1) return
  await session.run('caret.left')
  await session.run('caret.right', { extend: true })
}

export async function insertSign(session: WordSession, { svg, words }: ChosenSign): Promise<void> {
  await session.run('insert.picture', { data: await signPicture(svg), width: SIGN, alt: speakerOf(document.documentElement.lang)(words) })
}

const PRINT_SCALE = 200 / 72
const BACK: Readonly<Record<string, string>> = { web: 'view.webLayout', draft: 'view.draft', outline: 'view.outline' }

export async function printed(session: WordSession): Promise<HTMLElement> {
  const back = BACK[session.store.get().shown.mode]
  if (back) await session.run('view.printLayout')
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
  if (back) await session.run(back)
  const [width, height] = pages[0] ?? [595, 842]
  const style = document.createElement('style')
  style.textContent = `@page { size: ${width}pt ${height}pt; margin: 0; }`
  holder.append(style)
  return holder
}
