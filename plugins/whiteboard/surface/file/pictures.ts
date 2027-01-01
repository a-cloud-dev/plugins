import type { Shown } from '../draw/paint.ts'
import { freshId } from '../model/thing.ts'
import type { Paged } from './desk.ts'

export const LARGEST_SIDE = 2560
export const MOST_BYTES = 60_000_000
const LARGEST_FILE = 40_000_000
const QUALITY = 0.86
const KINDS = ['image/png', 'image/jpeg', 'image/webp', 'image/gif', 'image/svg+xml', 'image/avif', 'image/bmp']
const VECTOR_SCALE = 2
const READY_MS = 250
const READY_TRIES = 40

export type Added = { readonly key: string; readonly w: number; readonly h: number }
export type Refusal = 'kind' | 'size' | 'full' | 'sent'

export const isPicture = (file: Blob): boolean => KINDS.includes(file.type)

function urlOf(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = () => (typeof reader.result === 'string' ? resolve(reader.result) : reject(new Error('unreadable')))
    reader.onerror = () => reject(new Error('unreadable'))
    reader.readAsDataURL(blob)
  })
}

async function decoded(url: string): Promise<HTMLImageElement> {
  const image = new Image()
  image.src = url
  await image.decode()
  return image
}

async function shrunk(file: Blob): Promise<{ blob: Blob; w: number; h: number }> {
  const url = URL.createObjectURL(file)
  try {
    const image = await decoded(url)
    const isVector = file.type === 'image/svg+xml'
    const [w, h] = [image.naturalWidth || 400, image.naturalHeight || 300]
    const scale = Math.min(isVector ? VECTOR_SCALE : 1, LARGEST_SIDE / Math.max(w, h))
    const isKept = scale === 1 && ['image/png', 'image/jpeg', 'image/webp'].includes(file.type) && file.size < 1_500_000
    if (isKept) return { blob: file, w, h }
    const canvas = document.createElement('canvas')
    canvas.width = Math.max(1, Math.round(w * scale))
    canvas.height = Math.max(1, Math.round(h * scale))
    canvas.getContext('2d')?.drawImage(image, 0, 0, canvas.width, canvas.height)
    const type = file.type === 'image/jpeg' ? 'image/jpeg' : 'image/webp'
    const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done, type, QUALITY))
    if (!blob) throw new Error('unreadable')
    return { blob, w, h }
  } finally {
    URL.revokeObjectURL(url)
  }
}

export class Pictures {
  readonly urls = new Map<string, string>()
  private shown = new Map<string, Shown | null>()
  private asked = new Map<string, number>()
  private coming = new Map<string, Promise<string | null>>()

  constructor(private page: Paged, private onLoad: () => void, private again: () => Promise<void>) {}

  take(pictures: ReadonlyMap<string, string>): void {
    for (const [key, url] of pictures) if (!this.urls.has(key)) this.urls.set(key, url)
  }

  get used(): number {
    return [...this.urls.values()].reduce((sum, url) => sum + url.length, 0)
  }

  get = (key: string): Shown | null => {
    const known = this.shown.get(key)
    if (known === undefined) void this.load(key)
    return known ?? null
  }

  async add(file: Blob): Promise<Added | Refusal> {
    if (!isPicture(file)) return 'kind'
    if (file.size > LARGEST_FILE) return 'size'
    const made = await shrunk(file).catch(() => null)
    if (!made) return 'kind'
    const url = await urlOf(made.blob)
    if (this.used + url.length > MOST_BYTES) return 'full'
    const key = freshId(24)
    const upload = await this.page.area.upload(`${key}.${made.blob.type.split('/')[1] ?? 'png'}`, made.blob).catch(() => null)
    const answer = upload === null ? null : await this.page.ask('picture', { uploads: [upload], key })
    if (answer?.kept !== true) return 'sent'
    this.urls.set(key, url)
    return { key, w: made.w, h: made.h }
  }

  async ready(key: string): Promise<Shown | null> {
    for (let tries = 0; tries < READY_TRIES; tries += 1) {
      const shown = await this.load(key)
      if (shown) return shown
      await new Promise((done) => setTimeout(done, READY_MS))
    }
    return null
  }

  async load(key: string): Promise<Shown | null> {
    if (this.shown.has(key)) return this.shown.get(key) ?? null
    this.shown.set(key, null)
    const url = await this.held(key)
    const image = url ? await decoded(url).catch(() => null) : null
    if (!image) return this.later(key)
    this.shown.set(key, { image, w: image.naturalWidth, h: image.naturalHeight })
    this.onLoad()
    return this.shown.get(key) ?? null
  }

  held(key: string): Promise<string | null> {
    const url = this.urls.get(key)
    if (url !== undefined) return Promise.resolve(url)
    const coming = this.coming.get(key) ?? this.fetched(key).finally(() => this.coming.delete(key))
    this.coming.set(key, coming)
    return coming
  }

  renew(key: string): void {
    if (this.shown.get(key) !== null) return
    this.shown.delete(key)
    this.asked.delete(key)
    this.onLoad()
  }

  private later(key: string): null {
    const tries = (this.asked.get(key) ?? 0) + 1
    this.asked.set(key, tries)
    if (tries < 5) setTimeout(() => this.shown.delete(key) && this.onLoad(), 1500 * tries)
    return null
  }

  private async fetched(key: string): Promise<string | null> {
    if (!this.page.area.files.includes(`picture ${key}`)) await this.page.ask('fresh')
    const bytes = this.page.area.files.includes(`picture ${key}`) ? await this.page.file(`picture ${key}`) : null
    if (bytes) {
      const type = kindOf(new Uint8Array(bytes))
      const url = type ? await urlOf(new Blob([bytes], { type })) : null
      if (url) this.urls.set(key, url)
      return url
    }
    await this.again()
    return this.urls.get(key) ?? null
  }
}

export function kindOf(bytes: Uint8Array): string | null {
  const [a, b, c, d] = bytes
  if (a === 0x89 && b === 0x50 && c === 0x4e && d === 0x47) return 'image/png'
  if (a === 0xff && b === 0xd8 && c === 0xff) return 'image/jpeg'
  return a === 0x52 && b === 0x49 && c === 0x46 && d === 0x46 && bytes[8] === 0x57 ? 'image/webp' : null
}
