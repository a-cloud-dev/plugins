export type EngineKind = 'document' | 'presentation' | 'spreadsheet' | 'pdf'

export type CommandDescriptor = {
  id: string
  label: string
  location: string
  shortcut: string
  params: string
  enabled: boolean
  disabledReason: string | null
  replayable: boolean
  localOnly: boolean
  collab?: CollabClass
}

export type CollabClass = 'anchored' | 'exclusive' | 'local'

export type Outcome = {
  result: unknown
  revision: number
  changed: boolean
  selectionChanged: boolean
  dirty: boolean
  canUndo: boolean
  canRedo: boolean
  dirtyFromPage: number | null
}

export type PendingOp = { baseSeq: number; author: string; command: string; params: unknown }

export type CommittedOp = { seq: number; baseSeq: number; author: string; name?: string; command: string; params: unknown }

export type HistoryMode = 'coalesce' | 'perRun'

export type PageBox = { w: number; h: number; number: number }

export type CaretBox = { page: number; x: number; top: number; height: number; width: number }

export type SelectionBox = { page: number; x: number; y: number; w: number; h: number }

export type ViewInfo = {
  revision: number
  pages: PageBox[]
  caret: CaretBox | null
  selection: SelectionBox[]
  layoutMs: number
}

export type TileQuery = { page: number; x: number; y: number; w: number; h: number; scale: number }

export type Raster = { width: number; height: number; rgba: Uint8ClampedArray<ArrayBuffer> }

export type EngineState = {
  kind: EngineKind
  title: string
  revision: number
  dirty: boolean
  canUndo: boolean
  canRedo: boolean
  undoDepth: number
  words: number
  selectedText: string
}

export type Maybe<T> = T | Promise<T>

export type RawTile = { width: number; height: number; rgba: Uint8Array }

export type EngineBackend = {
  run: (id: string, params: string) => Maybe<string>
  commands: () => Maybe<string>
  view: (query: string) => Maybe<string>
  tile: (query: string) => Maybe<RawTile>
  state: () => Maybe<string>
  save: (format: string) => Maybe<Uint8Array>
  undo: () => Maybe<string>
  redo: () => Maybe<string>
  runRemote: (id: string, params: string) => Maybe<string>
  setHistoryMode: (mode: HistoryMode) => Maybe<void>
  setAuthor: (author: string) => Maybe<void>
  setAuthorName: (name: string) => Maybe<void>
  anchoredParams: (params: string) => Maybe<string>
  applyCommitted: (op: string) => Maybe<string>
  applyPending: (op: string) => Maybe<string>
  rewindPending: () => Maybe<string>
  setAutocorrect: (on: boolean) => Maybe<void>
  recover?: () => Maybe<{ replayed: number }>
}
