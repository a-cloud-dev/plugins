import type { FileView } from '../../page/generated.ts'
import { libraryFrom } from './keys.ts'
import { Refused, type Post } from './post.ts'

export type Attachment = { name: string; type: string; size: number; opens: Record<string, unknown>; url: string }
export type FileContent = { msgtype?: string; body?: string; filename?: string; file?: { url?: string } & Record<string, unknown>; info?: { mimetype?: string; size?: number } }

const PICTURES = new Set(['image/png', 'image/jpeg', 'image/gif', 'image/webp'])
const KINDS = new Set(['m.image', 'm.file', 'm.video', 'm.audio'])
const UNKNOWN = 'application/octet-stream'
const MOST_NAME = 200

export const isPicture = (type: string): boolean => PICTURES.has(type)

export class Luggage {
  private readonly packed = new Map<string, Attachment>()

  constructor(private readonly assets: string) {}

  async packs(file: File, upload: (sealed: Blob) => Promise<string>): Promise<string> {
    const library = await libraryFrom(this.assets)
    const [bytes, opens] = library.sealsFile(new Uint8Array(await file.arrayBuffer()))
    const id = await upload(new Blob([new Uint8Array(bytes)]))
    this.packed.set(id, { name: file.name, type: file.type || UNKNOWN, size: file.size, opens: JSON.parse(opens), url: '' })
    return id
  }

  async brings(post: Post, id: string): Promise<Attachment> {
    const attachment = this.packed.get(id)
    if (attachment === undefined) throw new Refused('library')
    if (attachment.url !== '') return attachment
    const brought = { ...attachment, url: await post.brings(id) }
    this.packed.set(id, brought)
    return brought
  }

  async opens(bytes: ArrayBuffer, how: string): Promise<Uint8Array<ArrayBuffer>> {
    const library = await libraryFrom(this.assets)
    return new Uint8Array(library.opensFile(new Uint8Array(bytes), how))
  }
}

export const contentOf = ({ name, type, size, opens, url }: Attachment): object => ({
  msgtype: isPicture(type) ? 'm.image' : 'm.file',
  body: name,
  info: { mimetype: type, size },
  file: { ...opens, url },
})

export function fileOf(content: FileContent, sent: FileView | null): { file: FileView; opens: string; text: string } | null {
  const { file, body = '', filename, info, msgtype = '' } = content
  if (!KINDS.has(msgtype) || !file || !sent || !file.url?.endsWith(`/${sent.address}`)) return null
  const name = (filename ?? body).slice(0, MOST_NAME)
  const media_type = msgtype === 'm.image' && isPicture(info?.mimetype ?? '') ? (info?.mimetype ?? '') : UNKNOWN
  return { file: { ...sent, name, media_type }, opens: JSON.stringify(file), text: filename === undefined || filename === body ? '' : body }
}
