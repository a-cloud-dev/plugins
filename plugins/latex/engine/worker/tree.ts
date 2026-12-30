import type { Files, Node, NodeOps, Stream, StreamOps } from './glue.ts'
import type { Shelves } from './shelves.ts'

const FOLDER = 0o40555
const FILE = 0o100444
const MISSING = 44
const INVALID = 28

type Sized = { size: number; bytes: () => Uint8Array }
export type Extra = ReadonlyMap<string, Uint8Array>

function looks(node: Node, size: number): Record<string, unknown> {
  const at = new Date(0)
  return { dev: 1, ino: node.id, mode: node.mode, nlink: 1, uid: 0, gid: 0, rdev: 0, size, atime: at, mtime: at, ctime: at, blksize: 4096, blocks: Math.ceil(size / 4096) }
}

export function mounted(files: Files, shelves: Shelves, extra: Extra, at: string): void {
  const sized = new WeakMap<Node, Sized>()

  const reading: StreamOps = {
    read({ node }, buffer, offset, length, position) {
      const bytes = sized.get(node)?.bytes()
      if (!bytes || position >= bytes.length) return 0
      const part = bytes.subarray(position, position + length)
      buffer.set(part, offset)
      return part.length
    },
    llseek({ node, position }: Stream, offset, whence) {
      const from = whence === 1 ? position : whence === 2 ? (sized.get(node)?.size ?? 0) : 0
      if (from + offset < 0) throw new files.ErrnoError(INVALID)
      return from + offset
    },
  }

  const child = (parent: Node | null, name: string, mode: number, ops: NodeOps): Node => {
    const node = files.createNode(parent, name, mode, 0)
    node.node_ops = ops
    node.stream_ops = mode === FILE ? reading : {}
    return node
  }
  const file: NodeOps = { getattr: (node) => looks(node, sized.get(node)?.size ?? 0) }

  const kind: NodeOps = {
    getattr: (node) => looks(node, 4096),
    lookup(parent, name) {
      const given = extra.get(`${parent.name}/${name}`)
      const found = given ? undefined : shelves.find(parent.name, name)
      if (!given && !found) throw new files.ErrnoError(MISSING)
      const node = child(parent, name, FILE, file)
      let held = given
      const bytes = (): Uint8Array => (held ??= found ? shelves.read(found) : new Uint8Array())
      sized.set(node, { size: given?.length ?? found?.size ?? 0, bytes })
      return node
    },
    readdir: (node) => ['.', '..', ...shelves.names(node.name)],
  }

  const kinds = new Set([...shelves.kinds, ...[...extra.keys()].map((key) => key.slice(0, key.indexOf('/')))])
  const top: NodeOps = {
    getattr: (node) => looks(node, 4096),
    lookup(parent, name) {
      if (!kinds.has(name)) throw new files.ErrnoError(MISSING)
      return child(parent, name, FOLDER, kind)
    },
    readdir: () => ['.', '..', ...kinds],
  }
  files.mkdirTree(at)
  files.mount({ mount: () => child(null, '/', FOLDER, top) }, {}, at)
}
