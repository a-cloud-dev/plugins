import { useState } from 'react'
import {
  BookOpen,
  ChevronDown,
  ChevronRight,
  Ellipsis,
  FileCode2,
  FileCog,
  FileInput,
  FilePlus2,
  FileText,
  Folder,
  FolderOpen,
  Lock,
  Pencil,
  Star,
  Trash2,
} from 'lucide-react'
import { Button, Menu, Modal, RowButton, StatusChip, TextField, ToolbarButton, type ProjectSource } from '@acloud/plugin-sdk'

type Props = {
  projectName: string
  files: ProjectSource[]
  active: string
  mainFile: string
  dirty: Set<string>
  onOpen: (path: string) => void
  onSetMain: (path: string) => void
  onInsertInput?: (path: string) => void
  onAdd?: (path: string) => Promise<void>
  onRename?: (path: string, nextPath: string) => Promise<void>
  onDelete?: (path: string) => Promise<void>
}

function fileIcon(path: string) {
  const lower = path.toLowerCase()
  if (lower.endsWith('.tex') || lower.endsWith('.ltx')) return <FileCode2 size={15} />
  if (lower.endsWith('.bib')) return <BookOpen size={15} />
  if (lower.endsWith('.sty') || lower.endsWith('.cls') || lower.endsWith('.bst')) return <FileCog size={15} />
  return <FileText size={15} />
}

function normalizeNewPath(raw: string): string {
  const trimmed = raw.trim().replace(/^\/+/, '')
  if (!trimmed) return ''
  if (/\.(?:tex|ltx|bib|cls|sty|bst|txt)$/i.test(trimmed)) return trimmed
  return trimmed + '.tex'
}

type BranchProps = Props & {
  prefix: string
  onStartRename: (path: string) => void
  onStartDelete: (path: string) => void
}

function Branch({ prefix, onStartRename, onStartDelete, ...props }: BranchProps) {
  const [closed, setClosed] = useState<string[]>([])
  const entries = props.files.filter(file => file.path.startsWith(prefix))
  const folders = [
    ...new Set(
      entries
        .map(file => file.path.slice(prefix.length).split('/'))
        .filter(parts => parts.length > 1)
        .map(parts => parts[0]),
    ),
  ].sort()

  const directFiles = entries
    .filter(file => !file.path.slice(prefix.length).includes('/'))
    .sort((a, b) => {
      if (a.path === props.mainFile) return -1
      if (b.path === props.mainFile) return 1
      return a.path.localeCompare(b.path)
    })

  return <>
    {folders.map(folder => {
      const open = !closed.includes(folder)
      return <div key={folder}>
        <RowButton aria-expanded={open} onClick={() => setClosed(open ? [...closed, folder] : closed.filter(name => name !== folder))}>
          {open ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
          {open ? <FolderOpen size={15} /> : <Folder size={15} />}
          <span className="outline-title">{folder}</span>
        </RowButton>
        {open && <div className="branch">
          <Branch {...props} prefix={prefix + folder + '/'} onStartRename={onStartRename} onStartDelete={onStartDelete} />
        </div>}
      </div>
    })}
    {directFiles.map(file => {
      const isTex = /\.(?:tex|ltx)$/i.test(file.path)
      const isMain = file.path === props.mainFile
      const menuEntries = [
        ...(isTex && !isMain ? [{ id: 'main', icon: Star, label: 'Set as main document', onSelect: () => props.onSetMain(file.path) }] : []),
        ...(isTex && !isMain && props.onInsertInput ? [{ id: 'input', icon: FileInput, label: 'Insert \\input in main', onSelect: () => props.onInsertInput?.(file.path) }] : []),
        ...(props.onRename && file.path !== 'main.tex' ? [{ id: 'rename', icon: Pencil, label: 'Rename or move', onSelect: () => onStartRename(file.path) }] : []),
        ...(props.onDelete && file.path !== 'main.tex' ? [{ id: 'delete', icon: Trash2, label: 'Delete file', onSelect: () => onStartDelete(file.path) }] : []),
      ]
      return <div className="tree-file-row" key={file.path}>
        <RowButton
          title={file.path}
          aria-current={props.active === file.path ? 'page' : undefined}
          className={props.active === file.path ? 'bg-selected text-selected-foreground tree-file-btn' : 'tree-file-btn'}
          onClick={() => props.onOpen(file.path)}
        >
          {fileIcon(file.path)}
          <span className="outline-title">{file.path.slice(prefix.length)}</span>
          {isMain && <StatusChip tone="primary" label="main" />}
          {props.dirty.has(file.path) && <span className="dirty-dot" aria-label="Unsaved">•</span>}
          {!file.canEdit && <Lock size={12} />}
        </RowButton>
        {menuEntries.length > 0 && <div className="tree-file-menu">
          <Menu align="end" trigger={<ToolbarButton label={`Actions for ${file.path}`} icon={Ellipsis} />} entries={menuEntries} />
        </div>}
      </div>
    })}
  </>
}

export function ProjectTree(props: Props) {
  const [newPath, setNewPath] = useState<string | null>(null)
  const [renaming, setRenaming] = useState<{ from: string; to: string } | null>(null)
  const [deleting, setDeleting] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  const add = async () => {
    if (!props.onAdd || !newPath?.trim() || busy) return
    const path = normalizeNewPath(newPath)
    if (!path) return setError('Enter a valid file name.')
    if (props.files.some(file => file.path === path)) return setError('That file already exists.')
    setBusy(true)
    setError('')
    try {
      await props.onAdd(path)
      setNewPath(null)
    } catch {
      setError('Could not create this file. Use .tex, .bib, .sty, .cls, .bst or .txt.')
    } finally { setBusy(false) }
  }

  const commitRename = async () => {
    if (!props.onRename || !renaming || !renaming.to.trim() || busy) return
    const nextPath = normalizeNewPath(renaming.to)
    if (!nextPath || nextPath === renaming.from) {
      setRenaming(null)
      return
    }
    if (props.files.some(file => file.path === nextPath)) return setError('A file with that path already exists.')
    setBusy(true)
    setError('')
    try {
      await props.onRename(renaming.from, nextPath)
      setRenaming(null)
    } catch {
      setError('Could not rename this file. Check the path and extension.')
    } finally { setBusy(false) }
  }

  const commitDelete = async () => {
    if (!props.onDelete || !deleting || busy) return
    setBusy(true)
    setError('')
    try {
      await props.onDelete(deleting)
      setDeleting(null)
    } catch {
      setError('Could not delete this file.')
    } finally { setBusy(false) }
  }

  return <div className="project-tree">
    <div className="panel-title">
      <span className="project-heading" title={props.projectName}>{props.projectName || 'Files'}</span>
      <div className="spacer" />
      {props.onAdd && <ToolbarButton label="New file" icon={FilePlus2} onClick={() => { setError(''); setNewPath('') }} />}
    </div>
    <Branch
      {...props}
      prefix=""
      onStartRename={path => { setError(''); setRenaming({ from: path, to: path }) }}
      onStartDelete={path => { setError(''); setDeleting(path) }}
    />

    {newPath !== null && <Modal
      title="New project file"
      onClose={() => { if (!busy) setNewPath(null) }}
      actions={<>
        <Button variant="text" disabled={busy} onClick={() => setNewPath(null)}>Cancel</Button>
        <Button variant="filled" disabled={busy || !newPath.trim()} onClick={() => void add()}>Create file</Button>
      </>}
    >
      <TextField
        label="File path"
        value={newPath}
        disabled={busy}
        onChange={event => setNewPath(event.target.value)}
        onKeyDown={event => { if (event.key === 'Enter') void add() }}
      />
      <div className="quick-paths">
        <Button variant="tonal" compact disabled={busy} onClick={() => setNewPath('sections/new-section.tex')}>sections/…tex</Button>
        <Button variant="tonal" compact disabled={busy} onClick={() => setNewPath('references.bib')}>references.bib</Button>
        <Button variant="tonal" compact disabled={busy} onClick={() => setNewPath('styles/custom.sty')}>styles/…sty</Button>
      </div>
      <span className="ac-muted">Supports nested folders and .tex, .bib, .sty, .cls, .bst, or .txt files.</span>
      {error && <span role="alert" className="modal-error">{error}</span>}
    </Modal>}

    {renaming && <Modal
      title="Rename or move file"
      onClose={() => { if (!busy) setRenaming(null) }}
      actions={<>
        <Button variant="text" disabled={busy} onClick={() => setRenaming(null)}>Cancel</Button>
        <Button variant="filled" disabled={busy || !renaming.to.trim()} onClick={() => void commitRename()}>Rename</Button>
      </>}
    >
      <TextField
        label="New path"
        value={renaming.to}
        disabled={busy}
        onChange={event => setRenaming({ ...renaming, to: event.target.value })}
        onKeyDown={event => { if (event.key === 'Enter') void commitRename() }}
      />
      {error && <span role="alert" className="modal-error">{error}</span>}
    </Modal>}

    {deleting && <Modal
      title="Delete file"
      onClose={() => { if (!busy) setDeleting(null) }}
      actions={<>
        <Button variant="text" disabled={busy} onClick={() => setDeleting(null)}>Cancel</Button>
        <Button variant="filled" disabled={busy} onClick={() => void commitDelete()}>Move to trash</Button>
      </>}
    >
      <p className="ac-muted">Move <strong>{deleting}</strong> to Drive trash? You can restore it later from Drive.</p>
      {error && <span role="alert" className="modal-error">{error}</span>}
    </Modal>}
  </div>
}
