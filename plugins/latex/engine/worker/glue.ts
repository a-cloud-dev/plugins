export type Node = {
  id: number
  name: string
  mode: number
  parent: Node
  node_ops: NodeOps
  stream_ops: StreamOps
}
export type Stream = { node: Node; position: number }
export type Looked = Record<string, unknown>
export type NodeOps = {
  getattr?: (node: Node) => Looked
  setattr?: () => void
  lookup?: (parent: Node, name: string) => Node
  readdir?: (node: Node) => string[]
}
export type StreamOps = {
  read?: (stream: Stream, buffer: Int8Array, offset: number, length: number, position: number) => number
  llseek?: (stream: Stream, offset: number, whence: number) => number
}
export type Files = {
  ErrnoError: new (code: number) => Error
  createNode: (parent: Node | null, name: string, mode: number, dev: number) => Node
  mount: (type: { mount: () => Node }, options: object, at: string) => void
  mkdirTree: (path: string) => void
  writeFile: (path: string, bytes: Uint8Array, options?: { canOwn: boolean }) => void
  readFile: (path: string) => Uint8Array
  readdir: (path: string) => string[]
  stat: (path: string) => { mode: number }
  analyzePath: (path: string) => { exists: boolean }
  isDir: (mode: number) => boolean
  chdir: (path: string) => void
}
export type Module = {
  FS: Files
  ENV: Record<string, string>
  callMain: (args: readonly string[]) => number
}
export type Settings = {
  noInitialRun: true
  wasmMemory?: WebAssembly.Memory
  thisProgram: string
  print: (line: string) => void
  printErr: (line: string) => void
  preRun: ((module: Module) => void)[]
  instantiateWasm: (imports: WebAssembly.Imports, done: (instance: WebAssembly.Instance, module: WebAssembly.Module) => void) => object
}
export type Glue = (settings: Settings) => Promise<Module>
