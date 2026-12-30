import type { Entry } from '../core/given.ts'
import { opened } from '../pdf/pages.ts'

const ENDS = ['', '.png', '.jpg', '.jpeg', '.pdf']
const WIDTH = 480

type Read = (blob: string) => Promise<ArrayBuffer>

export function pictureIn(entries: readonly Entry[], path: string): Entry | undefined {
  const plain = path.replace(/^\.\//, '')
  const files = entries.filter(({ blob }) => blob !== null)
  return ENDS.flatMap((end) => files.filter((one) => one.path === plain + end))[0] ?? ENDS.flatMap((end) => files.filter((one) => one.path.endsWith(`/${plain}${end}`)))[0]
}

export class Pictures {
  private readonly held = new Map<string, Promise<string | null>>()

  constructor(
    private readonly read: Read,
    private readonly assets: string,
  ) {}

  async find(entries: readonly Entry[], path: string): Promise<{ address: string } | null> {
    const entry = pictureIn(entries, path)
    if (!entry?.blob) return null
    const known = this.held.get(entry.blob) ?? this.drawn(entry.path, entry.blob).catch(() => null)
    this.held.set(entry.blob, known)
    const address = await known
    return address === null ? null : { address }
  }

  private async drawn(path: string, blob: string): Promise<string | null> {
    const bytes = new Uint8Array(await this.read(blob))
    if (/\.(png|jpe?g)$/i.test(path)) return URL.createObjectURL(new Blob([bytes], { type: /png$/i.test(path) ? 'image/png' : 'image/jpeg' }))
    if (!/\.pdf$/i.test(path)) return null
    const { document: file, pages } = await opened(bytes, this.assets)
    const [page] = pages
    if (!page) return null
    const viewport = page.proxy.getViewport({ scale: (WIDTH / page.width) * Math.min(2, devicePixelRatio) })
    const canvas = document.createElement('canvas')
    canvas.width = Math.ceil(viewport.width)
    canvas.height = Math.ceil(viewport.height)
    await page.proxy.render({ canvas, viewport }).promise
    const image = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve))
    await file?.loadingTask.destroy()
    return image ? URL.createObjectURL(image) : null
  }
}
