import type { FileEntry } from '@/types/api'

export type OfficeKindWire = 'document' | 'spreadsheet' | 'presentation' | 'pdf'

export type OfficeLimits = { maxModelBytes: number; maxCells: number; maxParagraphs: number; maxSlides: number; maxImageBytes: number; checkpointSeconds: number }

export type OfficeSummary = { modelBytes: number; cells: number; paragraphs: number; slides: number }

export type ReadOnlyReason = { code: 'viewer' | 'locked' | 'cannot_keep' | 'too_large'; message: string }

export type OfficeEditorProps = {
  file: FileEntry
  kind: OfficeKindWire
  permission: 'view' | 'edit'
  revision: string
  blank: boolean
  readOnly: ReadOnlyReason | null
  kept: { part: string; feature: string; count: number }[]
  limits: OfficeLimits
  summary: OfficeSummary
  parentId?: number
}

export type SavedOfficeWire = { file: FileEntry; revision: string; kept: { part: string; feature: string; count: number }[]; ids?: Record<string, string>; idMap?: Record<string, string>; reload?: boolean }
