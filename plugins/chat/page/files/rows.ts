import type { Table } from '@a-cloud/ui'
import type { FilesView, FolderLine, MessageView } from '../generated.ts'
import { whenOf } from '../shared/clock.ts'
import { nameOf } from '../shared/carried.ts'
import { signOf } from '../shared/kinds.ts'
import { sizeOf } from '../shared/sizes.ts'

type Look = Parameters<typeof Table>[0]
type Row = Look['rows'][number]
type Say = (key: string) => string

const PER_PAGE = 50
const MOST_LETTERS = 200

const cut = (text: string): string => {
  const letters = [...text]
  return letters.length > MOST_LETTERS / 2 ? `${letters.slice(0, 80).join('')}…${letters.slice(-16).join('')}` : text
}

export const columnsOf = (t: Say, isNarrow = false): Look['columns'] => [
  { key: 'name', title: t('files.name'), grow: isNarrow ? 'small' : true, sortable: true },
  { key: 'by', title: t('files.by'), sortable: true, hideOnNarrow: true },
  { key: 'when', title: t('files.when'), sortable: true },
  { key: 'size', title: t('files.size'), align: 'end', sortable: true, hideOnNarrow: true },
]

const folderRow = ({ id, name, count }: FolderLine, canMove: boolean, t: Say): Row => ({
  id: `folder:${id}`,
  cells: [[{ kind: 'icon', icon: 'folder', label: t('files.folder') }, { kind: 'text', text: cut(name) }], t(count === 1 ? 'folder.one' : 'folder.count').replace('{count}', String(count)), '', ''],
  actions: canMove ? [{ id: 'edit', icon: 'edit', label: t('folder.edit') }] : undefined,
})

function carriedActions({ file, mine }: MessageView, t: Say): NonNullable<Row['actions']> {
  if (file === null || file.hidden) return []
  if (file.node === null) return [{ id: 'keep', icon: 'download', label: t('keep.do') }]
  return [{ id: 'share', icon: 'people', label: t('file.share') }, ...(mine ? [{ id: 'copy', icon: 'copy' as const, label: t('files.copy') }] : [])]
}

const fileRow = (message: MessageView, canMove: boolean, t: Say): Row => {
  const { id, name, at, file } = message
  return {
    id,
    cells: [
      [{ kind: 'icon', icon: file?.hidden ? 'lock' : signOf(file?.media_type ?? '', file?.name ?? ''), label: t('files.file') }, { kind: 'text', text: file ? cut(nameOf(file, t)) : '' }],
      cut(name),
      whenOf(at, t('locale')),
      file && file.size > 0 ? sizeOf(file.size, t('locale')) : '',
    ],
    actions: [{ id: 'show', icon: 'comment', label: t('files.show') }, ...carriedActions(message, t), ...(canMove ? [{ id: 'move', icon: 'folder' as const, label: t('folder.move') }] : [])],
  }
}

export const foldersOf = ({ folder, folders, skip }: FilesView): FolderLine[] => (folder === null && skip === 0 ? folders : [])

export function rowsOf(files: FilesView, canSort: boolean, t: Say): Row[] {
  const hasPlace = files.folder !== null || files.folders.length > 0
  return [...foldersOf(files).map((folder) => folderRow(folder, canSort, t)), ...files.messages.map((message) => fileRow(message, canSort && hasPlace, t))]
}

export const pageOf = ({ skip, total, messages }: FilesView): Look['page'] => (total > PER_PAGE ? { from: skip + 1, to: skip + messages.length, total } : undefined)

export const turned = (skip: number, way: 'previous' | 'next'): number | null => (way === 'next' ? skip + PER_PAGE : Math.max(0, skip - PER_PAGE) || null)
