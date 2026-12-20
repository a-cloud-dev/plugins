import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import {
  AlertCircle,
  AlertTriangle,
  Bold,
  BookMarked,
  BookOpen,
  Braces,
  Check,
  Columns2,
  ChevronUp,
  ChevronDown,
  Download,
  Ellipsis,
  ExternalLink,
  Eye,
  FileText,
  FolderTree,
  Heading,
  History,
  Image as ImageIcon,
  Italic,
  Link2,
  List,
  ListOrdered,
  ListTree,
  MessageSquare,
  Minus,
  Package,
  PanelLeft,
  Play,
  Plus,
  RefreshCw,
  Search,
  SearchCode,
  Settings2,
  Sigma,
  Sparkles,
  Table2,
} from 'lucide-react'
import {
  type ProjectSource,
  Button,
  Menu,
  RowButton,
  SegmentedIcons,
  StatusChip,
  Toolbar,
  ToolbarButton,
  ToolbarDivider,
  postExportPdf,
  postOpenInOverleaf,
  usePluginEditor,
} from '@acloud/plugin-sdk'
import { AiAssistPanel } from './AiAssistPanel'
import { BibtexPanel } from './BibtexPanel'
import { CommentsPanel, type Collaborator } from './CommentsPanel'
import { CompileLog } from './CompileLog'
import { FindBar } from './FindBar'
import { HistoryPanel } from './HistoryPanel'
import { PackagesPanel } from './PackagesPanel'
import { PdfPreview } from './PdfPreview'
import { ProjectSearch } from './ProjectSearch'
import { ProjectTree } from './ProjectTree'
import { SourceTabs } from './SourceTabs'
import { SourceEditor } from './SourceEditor'
import { compileTex, disposeCompiler } from './compile'
import { compileOnServer, type Compiler } from './serverCompile'
import { countProjectWords, parseCompileLog, type LogIssue } from './logParser'
import { addUsePackage, removeUsePackage, type TexPackageSpec } from './packageCatalog'
import { outline, Preview } from './preview'

type Mode = 'split' | 'source' | 'preview'
type SideTab = 'search' | 'files' | 'packages' | 'bibtex' | 'comments' | 'history' | 'ai'

const DEFAULT_SIDEBAR = 232
const MIN_SIDEBAR = 210
const MAX_SIDEBAR = 440

export function App() {
  const [files, setFiles] = useState<ProjectSource[]>([])
  const [active, setActive] = useState('main.tex')
  const [mainFile, setMainFile] = useState('main.tex')
  const [dirty, setDirty] = useState(new Set<string>())
  const [saveError, setSaveError] = useState('')
  const saving = useRef(false)

  const file = files.find(item => item.path === active)
  const source = file?.text ?? ''
  const mainSource = files.find(item => item.path === mainFile)?.text ?? files.find(item => item.path === 'main.tex')?.text ?? ''

  const [mode, setMode] = useState<Mode>(() => window.innerWidth < 720 ? 'source' : 'split')
  const [showSidebar, setShowSidebar] = useState(() => window.innerWidth >= 900)
  const [sideTab, setSideTab] = useState<SideTab>('files')
  const [sidebarWidth, setSidebarWidth] = useState(DEFAULT_SIDEBAR)
  const [splitRatio, setSplitRatio] = useState(50)
  const [query, setQuery] = useState('')
  const [showFind, setShowFind] = useState(false)
  const [autoCompile, setAutoCompile] = useState(false)
  const [compiler, setCompiler] = useState<Compiler>('browser')
  const [cached, setCached] = useState(false)
  const [collaborators, setCollaborators] = useState<Collaborator[]>([])
  const [remoteChanged, setRemoteChanged] = useState<string[]>([])
  const [pendingAiPrompt, setPendingAiPrompt] = useState<string | undefined>()

  const [pdf, setPdf] = useState<{ bytes: Uint8Array; files: ProjectSource[]; main: string; durationMs: number } | null>(null)
  const [pdfPage, setPdfPage] = useState<[number, number] | null>(null)
  const [compiling, setCompiling] = useState(false)
  const [log, setLog] = useState('')
  const [showLog, setShowLog] = useState(false)
  const job = useRef<ReturnType<typeof compileTex> | null>(null)

  const [offset, setOffset] = useState(0)
  const [position, setPosition] = useState<[number, number]>([1, 1])
  const [zoom, setZoom] = useState(100)
  const input = useRef<HTMLTextAreaElement>(null)
  const workspaceRef = useRef<HTMLDivElement>(null)
  const current = useRef(source)
  current.current = source

  const editor = usePluginEditor(loaded => {
    const previous = job.current
    job.current = null
    previous?.cancel()
    setCompiling(false)
    setCompiler('browser')
    setCached(false)
    const initialFiles = loaded.project?.files ?? [{ path: 'main.tex', text: loaded.text, canEdit: loaded.canEdit }]
    const initialActive = loaded.project?.active ?? 'main.tex'
    setFiles(initialFiles)
    setActive(initialActive)
    setMainFile('main.tex')
    setDirty(new Set())
    setSaveError('')
    setPdf(null)
    setPdfPage(null)
    setLog('')
    setShowLog(false)
    setRemoteChanged([])
    if (loaded.project) {
      setAutoCompile(true)
    }
  })

  const { call, setDirty: notifyDirty } = editor
  const project = editor.file?.project
  const aiEnabled = editor.file?.aiEnabled === true
  const canEdit = Boolean(editor.file?.canEdit && file?.canEdit)
  const latest = useRef(files)
  latest.current = files
  const dirtyRef = useRef(dirty)
  dirtyRef.current = dirty

  useEffect(() => {
    editor.registerSaveHandler(async () => {
      if (!project) return editor.saveText(current.current)
      if (saving.current) return
      const pending = files.filter(item => dirty.has(item.path))
      if (!pending.length) return
      saving.current = true
      setSaveError('')
      try {
        for (const item of pending) {
          await editor.call('tex:save', { path: item.path, text: item.text })
        }
        if (latest.current === files) {
          setDirty(new Set())
          editor.setDirty(false)
          editor.toast('Saved project files')
        }
      } catch {
        setSaveError('Could not save all files. Check for changes in Drive before retrying.')
      } finally {
        saving.current = false
      }
    })
  }, [editor, files, dirty, project])

  const syncFromServer = useCallback(async (forceAll = false) => {
    if (!project) return
    try {
      const res = await call<{ files: ProjectSource[] } | null>('tex:reload', {})
      if (!res?.files) return
      setFiles(prev => {
        const localByPath = new Map(prev.map(item => [item.path, item]))
        return res.files.map(remote => {
          if (!forceAll && dirtyRef.current.has(remote.path)) {
            return localByPath.get(remote.path) ?? remote
          }
          return remote
        })
      })
      if (forceAll) {
        setDirty(new Set())
        notifyDirty(false)
      }
      setRemoteChanged([])
    } catch {
      return
    }
  }, [call, notifyDirty, project])

  const cursor = useRef({ activePath: active, line: position[0] })
  cursor.current = { activePath: active, line: position[0] }
  useEffect(() => {
    if (!project) return
    let stopped = false
    let pending = false
    const beat = async () => {
      if (stopped || document.hidden || pending) return
      try {
        pending = true
        const res = await call<{ collaborators: Collaborator[]; changedPaths: string[] }>('tex:presence', cursor.current)
        if (stopped || !res) return
        setCollaborators(res.collaborators ?? [])
        const changed = res.changedPaths ?? []
        if (changed.length > 0) {
          const conflicting = changed.filter(path => dirtyRef.current.has(path))
          if (conflicting.length > 0) setRemoteChanged(conflicting)
          else void syncFromServer(false)
        }
      } catch {
        return
      } finally { pending = false }
    }
    void beat()
    const timer = window.setInterval(() => void beat(), 5000)
    return () => {
      stopped = true
      window.clearInterval(timer)
    }
  }, [project, call, syncFromServer])

  const locations = useRef(new Map<string, { start: number; end: number; top: number; left: number }>())
  const openFile = useCallback((path: string) => {
    const field = input.current
    if (field) locations.current.set(active, {
      start: field.selectionStart, end: field.selectionEnd, top: field.scrollTop, left: field.scrollLeft,
    })
    const location = locations.current.get(path)
    requestAnimationFrame(() => {
      const next = input.current
      if (!next) return
      next.focus({ preventScroll: true })
      next.setSelectionRange(location?.start ?? 0, location?.end ?? 0)
      next.scrollTop = location?.top ?? 0
      next.scrollLeft = location?.left ?? 0
      const lines = next.value.slice(0, next.selectionStart).split('\n')
      setPosition([lines.length, lines.at(-1)!.length + 1])
      setOffset(next.selectionStart)
    })
    setActive(path)
    setPosition([1, 1])
    setOffset(0)
    if (mode === 'preview') setMode(window.innerWidth < 720 ? 'source' : 'split')
    if (window.innerWidth < 720) setShowSidebar(false)
  }, [active, mode])

  const addFile = async (path: string, initialText?: string) => {
    const added = await editor.call<ProjectSource>('tex:add', initialText !== undefined ? { path, text: initialText } : { path })
    setFiles(previous => [...previous, added])
    if (initialText === undefined) openFile(added.path)
    return added
  }

  const renameFile = async (path: string, nextPath: string) => {
    const moved = await editor.call<ProjectSource>('tex:rename', { path, nextPath })
    setFiles(previous => previous.map(item => item.path === path ? { ...item, path: moved.path } : item))
    setDirty(previous => {
      if (!previous.has(path)) return previous
      const next = new Set(previous)
      next.delete(path)
      next.add(moved.path)
      return next
    })
    if (active === path) setActive(moved.path)
    if (mainFile === path) setMainFile(moved.path)
  }

  const deleteFile = async (path: string) => {
    await editor.call('tex:delete', { path })
    setFiles(previous => previous.filter(item => item.path !== path))
    setDirty(previous => {
      if (!previous.has(path)) return previous
      const next = new Set(previous)
      next.delete(path)
      return next
    })
    if (active === path) setActive('main.tex')
    if (mainFile === path) setMainFile('main.tex')
  }

  useEffect(() => () => {
    job.current?.cancel()
    disposeCompiler()
  }, [])

  const attempted = useRef<{ files: ProjectSource[]; main: string } | null>(null)
  const compile = useCallback(async (overrideMain?: string, background = false) => {
    if (job.current) return
    if (background && compiler !== 'browser') return
    const targetMain = overrideMain ?? mainFile
    const snapshot = latest.current
    const targetSource = snapshot.find(item => item.path === targetMain)?.text ?? ''
    if (!targetSource.trim()) return
    if (!background && mode === 'source') setMode(window.innerWidth < 720 ? 'preview' : 'split')
    attempted.current = { files: snapshot, main: targetMain }
    setCompiling(true)
    const task = compiler === 'browser'
      ? compileTex(snapshot.map(item => [item.path, item.text]), targetMain)
      : compileOnServer(call, compiler, snapshot, targetMain)
    try {
      job.current = task
      const result = await task.result
      if (job.current !== task) return
      setCached('cached' in result && result.cached === true)
      setLog(result.log)
      if (result.ok && result.pdf) {
        setPdf({ bytes: result.pdf, files: snapshot, main: targetMain, durationMs: result.durationMs })
        setShowLog(false)
      } else {
        setShowLog(true)
      }
    } catch (error) {
      if (job.current !== task) return
      const message = error instanceof Error ? error.message : String(error)
      if (message !== 'Compilation cancelled') {
        setLog(message)
        setShowLog(true)
      }
    } finally {
      if (job.current === task) {
        job.current = null
        setCompiling(false)
      }
    }
  }, [mainFile, mode, compiler, call])

  const selectCompiler = (next: Compiler) => {
    if (next === compiler) return
    const previous = job.current
    job.current = null
    previous?.cancel()
    setCompiling(false)
    setCompiler(next)
    setAutoCompile(false)
    setPdf(null)
    setPdfPage(null)
    setLog('')
    setShowLog(false)
    setCached(false)
    attempted.current = null
  }

  useEffect(() => {
    if (!autoCompile || compiler !== 'browser' || !mainSource.trim()) return
    if (pdf && pdf.files === files && pdf.main === mainFile) return
    if (compiling || (attempted.current?.files === files && attempted.current.main === mainFile)) return
    const delay = pdf ? 1100 : 350
    const timer = window.setTimeout(() => {
      void compile(undefined, true)
    }, delay)
    return () => window.clearTimeout(timer)
  }, [autoCompile, compiler, files, mainFile, mainSource, pdf, compile, compiling])

  useEffect(() => {
    const shortcut = (event: KeyboardEvent) => {
      const mod = event.ctrlKey || event.metaKey
      if (mod && event.key === 'Enter' && mainSource.trim()) {
        event.preventDefault()
        void compile()
      } else if (project && mod && event.shiftKey && event.key.toLowerCase() === 'f') {
        event.preventDefault()
        setSideTab('search')
        setShowSidebar(true)
      } else if (mod && event.key.toLowerCase() === 'f') {
        event.preventDefault()
        if (mode === 'preview') setMode('split')
        setShowFind(true)
      }
    }
    window.addEventListener('keydown', shortcut)
    return () => window.removeEventListener('keydown', shortcut)
  }, [compile, mainSource, mode, project])

  const focusRange = useCallback((start: number, end: number) => {
    if (mode === 'preview') setMode(window.innerWidth < 720 ? 'source' : 'split')
    setOffset(start)
    requestAnimationFrame(() => {
      const field = input.current
      if (!field) return
      field.focus()
      field.setSelectionRange(start, end)
      const before = field.value.slice(0, start)
      const lines = before.split('\n')
      setPosition([lines.length, lines[lines.length - 1].length + 1])
      const line = field.parentElement?.querySelector<HTMLElement>(`[data-line="${lines.length}"]`)
      field.scrollTop = Math.max(0, (line?.offsetTop ?? 0) - 66)
      field.scrollLeft = 0
    })
  }, [mode])

  const jumpToFileOffset = useCallback((targetPath: string, at: number) => {
    if (targetPath !== active) {
      openFile(targetPath)
      requestAnimationFrame(() => focusRange(at, at))
    } else {
      focusRange(at, at)
    }
  }, [active, focusRange, openFile])

  const jumpToFileLine = useCallback((targetPath: string, line: number) => {
    const targetFile = latest.current.find(item => item.path === targetPath) ?? latest.current.find(item => item.path === active)
    if (!targetFile) return
    const at = targetFile.text.split('\n').slice(0, Math.max(0, line - 1)).reduce((sum, text) => sum + text.length + 1, 0)
    if (showLog && mode === 'preview') setShowLog(false)
    jumpToFileOffset(targetFile.path, at)
  }, [active, jumpToFileOffset, mode, showLog])

  const issues = useMemo(() => parseCompileLog(log, files, mainFile), [log, files, mainFile])
  const errorCount = useMemo(() => issues.filter(i => i.severity === 'error').length, [issues])
  const warningCount = useMemo(() => issues.filter(i => i.severity === 'warning').length, [issues])
  const activeIssues = useMemo(() => issues.filter(i => i.file === active), [issues, active])

  const projectHeadings = useMemo(() => {
    const texFiles = files.filter(item => /\.(?:tex|ltx)$/i.test(item.path))
    const documents = new Map(texFiles.map(item => [item.path, item.text]))
    const visited = new Set<string>()
    const headings: (ReturnType<typeof outline>[number] & { file: string })[] = []
    const visit = (path: string) => {
      const text = documents.get(path)
      if (!text || visited.has(path)) return
      visited.add(path)
      const visible = text.replace(/(?<!\\)%[^\n]*/g, comment => ' '.repeat(comment.length))
      const local = outline(visible)
      let index = 0
      for (const match of visible.matchAll(/\\(?:input|include)\s*\{([^{}\n]+)\}/g)) {
        while (index < local.length && local[index].offset < match.index) {
          headings.push({ ...local[index++], file: path })
        }
        const target = match[1].trim().replace(/^\.\//, '')
        visit(documents.has(target) ? target : target + '.tex')
      }
      while (index < local.length) headings.push({ ...local[index++], file: path })
    }
    visit(mainFile)
    for (const path of documents.keys()) visit(path)
    return headings
  }, [files, mainFile])

  const activeHeadingKey = useMemo(() => {
    const inActive = projectHeadings.filter(h => h.file === active && h.offset <= offset)
    const last = inActive.at(-1)
    return last ? `${last.file}:${last.offset}` : undefined
  }, [projectHeadings, active, offset])

  const wordCount = useMemo(() => countProjectWords(files), [files])

  const updateFileText = useCallback((targetPath: string, value: string) => {
    setFiles(previous => previous.map(item => item.path === targetPath ? { ...item, text: value } : item))
    if (project) setDirty(previous => new Set(previous).add(targetPath))
    editor.setDirty(true)
  }, [editor, project])

  const update = useCallback((value: string) => updateFileText(active, value), [active, updateFileText])

  const insert = useCallback((before: string, after = '') => {
    if (!canEdit) return
    const el = input.current
    const start = el?.selectionStart ?? source.length
    const end = el?.selectionEnd ?? start
    update(source.slice(0, start) + before + source.slice(start, end) + after + source.slice(end))
    if (mode === 'preview') setMode(window.innerWidth < 720 ? 'source' : 'split')
    requestAnimationFrame(() => {
      input.current?.focus()
      input.current?.setSelectionRange(start + before.length, end + before.length)
    })
  }, [canEdit, mode, source, update])

  const insertInputIntoMain = useCallback((subPath: string) => {
    const target = files.find(item => item.path === mainFile)
    if (!target?.canEdit) return
    const refPath = subPath.replace(/\.tex$/i, '')
    const directive = `\\input{${refPath}}\n`
    if (target.text.includes(`\\input{${refPath}}`)) {
      editor.toast(`${subPath} is already included in ${mainFile}`)
      return
    }
    const marker = target.text.lastIndexOf('\\end{document}')
    const nextText = marker >= 0
      ? target.text.slice(0, marker) + directive + target.text.slice(marker)
      : target.text + '\n' + directive
    updateFileText(mainFile, nextText)
    editor.toast(`Added \\input{${refPath}} to ${mainFile}`)
  }, [files, mainFile, updateFileText, editor])

  const togglePackage = async (spec: TexPackageSpec, currentlyActive: boolean) => {
    if (currentlyActive) {
      updateFileText(mainFile, removeUsePackage(mainSource, spec.name))
      editor.toast(`Removed \\usepackage{${spec.name}}`)
      return
    }
    if (!spec.bundled && spec.filePath && spec.source && project) {
      if (!files.some(f => f.path === spec.filePath)) {
        await addFile(spec.filePath, spec.source)
      }
    }
    updateFileText(mainFile, addUsePackage(mainSource, spec.name, spec.options))
    editor.toast(`Added \\usepackage{${spec.name}}`)
  }

  const installCustomPackage = async (name: string, ext: '.sty' | '.cls', code: string) => {
    const path = `packages/${name}${ext}`
    if (!files.some(f => f.path === path)) {
      await addFile(path, code)
    } else {
      updateFileText(path, code)
    }
    if (ext === '.sty') {
      updateFileText(mainFile, addUsePackage(mainSource, name))
    }
    editor.toast(`Installed ${path}`)
  }

  const changeBibStyle = (style: string) => {
    let next = mainSource
    if (/\\bibliographystyle\{[^{}]+\}/.test(next)) {
      next = next.replace(/\\bibliographystyle\{[^{}]+\}/, `\\bibliographystyle{${style}}`)
    } else {
      const marker = next.lastIndexOf('\\end{document}')
      const block = `\n\\bibliographystyle{${style}}\n\\bibliography{references}\n`
      next = marker >= 0 ? next.slice(0, marker) + block + next.slice(marker) : next + block
    }
    updateFileText(mainFile, next)
    editor.toast(`Citation style set to ${style}`)
  }

  const addBibEntry = async (snippet: string) => {
    const existingBib = files.find(f => f.path.toLowerCase().endsWith('.bib'))
    if (existingBib) {
      const sep = existingBib.text.endsWith('\n') ? '\n' : '\n\n'
      updateFileText(existingBib.path, existingBib.text + sep + snippet + '\n')
      editor.toast(`Added entry to ${existingBib.path}`)
    } else if (project) {
      await addFile('references.bib', snippet + '\n')
      if (!/\\bibliography\{/.test(mainSource)) {
        changeBibStyle('plain')
      }
      editor.toast('Created references.bib with new entry')
    }
  }

  const selectSnippet = (value: string) => {
    if (value === 'section') insert('\\section{', '}\n')
    else if (value === 'subsection') insert('\\subsection{', '}\n')
    else if (value === 'equation') insert('\n\\[\n  ', '\n\\]\n')
    else if (value === 'align') insert('\n\\begin{align}\n  a &= b \\\\\n  ', '\n\\end{align}\n')
    else if (value === 'list') insert('\n\\begin{itemize}\n  \\item ', '\n\\end{itemize}\n')
    else if (value === 'enum') insert('\n\\begin{enumerate}\n  \\item ', '\n\\end{enumerate}\n')
    else if (value === 'table') insert('\n\\begin{table}[h]\n\\centering\n\\begin{tabular}{lc}\n\\toprule\nColumn A & Column B \\\\\n\\midrule\nItem & ', ' \\\\\n\\bottomrule\n\\end{tabular}\n\\caption{Table caption.}\n\\end{table}\n')
    else if (value === 'figure') insert('\n\\begin{figure}[h]\n\\centering\n% \\includegraphics[width=0.8\\linewidth]{figure}\n\\caption{', '}\n\\label{fig:example}\n\\end{figure}\n')
    else if (value === 'cite') insert('\\cite{', '}')
    else if (value === 'ref') insert('\\ref{', '}')
    else if (value === 'document') insert('\\documentclass{article}\n\\usepackage{amsmath}\n\\begin{document}\n', '\n\\end{document}\n')
  }

  const openPanel = (tab: SideTab) => {
    if (showSidebar && sideTab === tab) {
      setShowSidebar(false)
    } else {
      setSideTab(tab)
      setShowSidebar(true)
    }
  }

  const askAiForIssue = (issue: LogIssue) => {
    if (issue.line) jumpToFileLine(issue.file, issue.line)
    setSideTab('ai')
    setShowSidebar(true)
    setPendingAiPrompt(`Fix this LaTeX error in ${issue.file} near line ${issue.line ?? 1}: "${issue.message}" (${issue.detail}). Explain briefly and provide the fixed LaTeX code block.`)
  }

  const startSidebarResize = (event: React.PointerEvent<HTMLDivElement>) => {
    event.preventDefault()
    const startX = event.clientX
    const startW = sidebarWidth
    const onMove = (e: PointerEvent) => {
      setSidebarWidth(Math.max(MIN_SIDEBAR, Math.min(MAX_SIDEBAR, startW + (e.clientX - startX))))
    }
    const onUp = () => {
      window.removeEventListener('pointermove', onMove)
      window.removeEventListener('pointerup', onUp)
    }
    window.addEventListener('pointermove', onMove)
    window.addEventListener('pointerup', onUp)
  }

  const startSplitResize = (event: React.PointerEvent<HTMLDivElement>) => {
    event.preventDefault()
    const container = workspaceRef.current
    if (!container) return
    const onMove = (e: PointerEvent) => {
      const rect = container.getBoundingClientRect()
      const leftOffset = (container.querySelector('.source-pane')?.getBoundingClientRect().left ?? rect.left) - rect.left
      const avail = Math.max(200, rect.width - leftOffset)
      const pct = ((e.clientX - rect.left - leftOffset) / avail) * 100
      setSplitRatio(Math.max(28, Math.min(72, pct)))
    }
    const onUp = () => {
      window.removeEventListener('pointermove', onMove)
      window.removeEventListener('pointerup', onUp)
    }
    window.addEventListener('pointermove', onMove)
    window.addEventListener('pointerup', onUp)
  }

  const preview = useRef<HTMLDivElement>(null)
  const goToPage = (page: number) => {
    preview.current?.querySelector(`[data-pdf-page="${page}"]`)?.scrollIntoView({ block: 'start' })
  }

  const texCandidates = useMemo(() => files.filter(item => /\.(?:tex|ltx)$/i.test(item.path)), [files])
  const pdfUpToDate = Boolean(pdf && pdf.files === files && pdf.main === mainFile)

  return <div className="ac-app ac-col tex-app">
    <Toolbar label="LaTeX">
      <div className="tools source-tools">
        <ToolbarButton label="Toggle sidebar" icon={PanelLeft} pressed={showSidebar} onClick={() => setShowSidebar(v => !v)} />
        <ToolbarDivider />
        <Menu restoreFocus={false} trigger={<ToolbarButton label="Insert" text="Insert" menu icon={Plus} disabled={!canEdit} />} entries={[
          { id: 'section', icon: Heading, label: 'Section', onSelect: () => selectSnippet('section') },
          { id: 'subsection', icon: Heading, label: 'Subsection', onSelect: () => selectSnippet('subsection') },
          { id: 'equation', icon: Sigma, label: 'Display equation', onSelect: () => selectSnippet('equation') },
          { id: 'align', icon: Sigma, label: 'Aligned equations', onSelect: () => selectSnippet('align') },
          { id: 'table', icon: Table2, label: 'Booktabs table', onSelect: () => selectSnippet('table') },
          { id: 'figure', icon: ImageIcon, label: 'Figure block', onSelect: () => selectSnippet('figure') },
          { id: 'list', icon: List, label: 'Bullet list', onSelect: () => selectSnippet('list') },
          { id: 'enum', icon: ListOrdered, label: 'Numbered list', onSelect: () => selectSnippet('enum') },
          { id: 'cite', icon: BookMarked, label: 'Citation (\\cite)', onSelect: () => selectSnippet('cite') },
          { id: 'ref', icon: Link2, label: 'Reference (\\ref)', onSelect: () => selectSnippet('ref') },
          { id: 'document', icon: FileText, label: 'Article template', onSelect: () => selectSnippet('document') },
        ]} />
        <div className="tools formatting">
          <ToolbarButton disabled={!canEdit} label="Bold (Ctrl+B)" icon={Bold} onClick={() => insert('\\textbf{', '}')} />
          <ToolbarButton disabled={!canEdit} label="Italic (Ctrl+I)" icon={Italic} onClick={() => insert('\\emph{', '}')} />
          <ToolbarButton disabled={!canEdit} label="Inline math (Ctrl+M)" icon={Sigma} onClick={() => insert('$', '$')} />
          <ToolbarButton disabled={!canEdit} label="Cite from BibTeX" icon={BookMarked} onClick={() => openPanel('bibtex')} />
        </div>
        <ToolbarDivider />
        <ToolbarButton
          label="Find and replace (Ctrl+F)"
          icon={Search}
          pressed={showFind}
          onClick={() => {
            if (mode === 'preview') setMode('split')
            setShowFind(v => !v)
          }}
        />
      </div>

      <SegmentedIcons label="Workspace" onPick={id => setMode(id as Mode)} items={[
        { id: 'source', icon: Braces, label: 'Code', selected: mode === 'source' },
        { id: 'split', icon: Columns2, label: 'Split', selected: mode === 'split' },
        { id: 'preview', icon: Eye, label: 'PDF', selected: mode === 'preview' },
      ]} />

      <div className="tools output-tools">
        {compiling ? <Button variant="outlined" compact onClick={() => job.current?.cancel()}>{compiler === 'browser' ? 'Cancel' : 'Stop waiting'}</Button> :
          <Button variant="filled" compact title="Compile PDF (Ctrl or ⌘ + Enter)" disabled={!mainSource.trim()} onClick={() => void compile()}>
            <Play size={14} /> Compile PDF
          </Button>}
        <Menu
          align="end"
          trigger={<ToolbarButton label="Compiler settings" icon={Settings2} />}
          entries={[
            ...(['browser', ...(editor.file?.serverTex ? ['pdflatex', 'xelatex', 'lualatex'] as const : [])] as Compiler[]).map(engine => ({
              id: 'compiler:' + engine,
              icon: engine === compiler ? Check : Settings2,
              label: engine === 'browser' ? 'Browser · pdfLaTeX' : `Server · ${engine}`,
              onSelect: () => selectCompiler(engine),
            })),
            ...(compiler !== 'browser' ? [{
              id: 'server-bibliography',
              icon: BookOpen,
              label: 'Server detects BibTeX / Biber automatically',
              disabled: true,
            }] : []),
            {
              id: 'auto',
              icon: autoCompile ? Check : Sparkles,
              label: autoCompile ? 'Auto-compile: On' : 'Auto-compile: Off',
              disabled: compiler !== 'browser',
              onSelect: () => setAutoCompile(v => !v),
            },
            ...(texCandidates.length > 1
              ? texCandidates.map(candidate => ({
                  id: 'main:' + candidate.path,
                  icon: candidate.path === mainFile ? Check : FileText,
                  label: `Main: ${candidate.path}`,
                  onSelect: () => {
                    setMainFile(candidate.path)
                    void compile(candidate.path)
                  },
                }))
              : []),
          ]}
        />
        <ToolbarButton
          icon={errorCount > 0 ? AlertCircle : warningCount > 0 ? AlertTriangle : FileText}
          label="Compile log"
          text={errorCount > 0 ? String(errorCount) : warningCount > 0 ? String(warningCount) : undefined}
          pressed={showLog && mode !== 'source'}
          onClick={() => {
            if (mode === 'source') setMode(window.innerWidth < 720 ? 'preview' : 'split')
            setShowLog(mode === 'source' || !showLog)
          }}
        />
        <ToolbarButton
          icon={Download}
          label="Export compiled PDF"
          disabled={!pdf || !pdfUpToDate || editor.file?.exportFormat !== 'overleaf'}
          onClick={() => { if (pdf) postExportPdf(pdf.bytes) }}
        />
        <Menu align="end" trigger={<ToolbarButton label="More actions" icon={Ellipsis} />} entries={[
          { id: 'overleaf', label: 'Open in Overleaf', icon: ExternalLink, disabled: !source.trim() || editor.file?.exportFormat !== 'overleaf', onSelect: () => postOpenInOverleaf(current.current) },
        ]} />
      </div>
    </Toolbar>

    {remoteChanged.length > 0 && <div className="sync-banner" role="status">
      <RefreshCw size={14} />
      <span>Collaborator updated {remoteChanged.join(', ')}.</span>
      <div className="spacer" />
      <Button variant="tonal" compact onClick={() => void syncFromServer(true)}>Reload latest</Button>
    </div>}

    <div className="workspace" ref={workspaceRef}>
      <nav className="activity-rail" aria-label="TeX tools">
        <ToolbarButton icon={FolderTree} label="Files & Outline" pressed={showSidebar && sideTab === 'files'} onClick={() => openPanel('files')} />
        {project && <ToolbarButton icon={SearchCode} label="Search project" shortcut="Ctrl+Shift+F" pressed={showSidebar && sideTab === 'search'} onClick={() => openPanel('search')} />}
        <ToolbarButton icon={Package} label="Packages & Libraries" pressed={showSidebar && sideTab === 'packages'} onClick={() => openPanel('packages')} />
        <ToolbarButton icon={BookOpen} label="BibTeX & Citations" pressed={showSidebar && sideTab === 'bibtex'} onClick={() => openPanel('bibtex')} />
        <ToolbarButton icon={MessageSquare} label="Review & Comments" pressed={showSidebar && sideTab === 'comments'} onClick={() => openPanel('comments')} />
        <ToolbarButton icon={History} label="Version History" pressed={showSidebar && sideTab === 'history'} onClick={() => openPanel('history')} />
        {aiEnabled && <ToolbarButton icon={Sparkles} label="AI Assistant" pressed={showSidebar && sideTab === 'ai'} onClick={() => openPanel('ai')} />}
      </nav>

      {showSidebar && <>
        <aside className="outline" style={{ width: sidebarWidth }}>
          {sideTab === 'files' && <>
            {project && <ProjectTree
              projectName={project.name}
              files={files}
              active={active}
              mainFile={mainFile}
              dirty={dirty}
              onOpen={openFile}
              onSetMain={path => {
                setMainFile(path)
                void compile(path)
              }}
              onInsertInput={editor.file?.canEdit ? insertInputIntoMain : undefined}
              onAdd={editor.file?.canEdit ? path => addFile(path).then(() => undefined) : undefined}
              onRename={editor.file?.canEdit ? renameFile : undefined}
              onDelete={editor.file?.canEdit ? deleteFile : undefined}
            />}
            <div className="outline-section">
              <div className="panel-title"><ListTree size={14} /> Outline</div>
              {projectHeadings.length ? projectHeadings.map(h => {
                const key = `${h.file}:${h.offset}`
                return <RowButton
                  key={key}
                  title={project ? `${h.title} (${h.file})` : h.title}
                  aria-current={activeHeadingKey === key ? 'location' : undefined}
                  className={activeHeadingKey === key ? 'bg-selected text-selected-foreground' : ''}
                  style={{ paddingLeft: 8 + Math.max(0, h.level) * 12 }}
                  onClick={() => jumpToFileOffset(h.file, h.offset)}
                >
                  <span className="outline-title">{h.title}</span>
                </RowButton>
              }) : <p>Add a \section{'{…}'} to build an outline.</p>}
            </div>
          </>}

          {sideTab === 'search' && <ProjectSearch files={files} query={query} change={setQuery}
            jump={(path, start, end) => {
              openFile(path)
              requestAnimationFrame(() => focusRange(start, end))
            }} />}

          {sideTab === 'packages' && <PackagesPanel
            mainSource={mainSource}
            files={files}
            canEdit={Boolean(editor.file?.canEdit)}
            hasProject={Boolean(project)}
            onTogglePackage={togglePackage}
            onInstallCustom={installCustomPackage}
          />}

          {sideTab === 'bibtex' && <BibtexPanel
            files={files}
            mainSource={mainSource}
            canEdit={Boolean(editor.file?.canEdit)}
            onCite={key => insert(`\\cite{${key}}`)}
            onChangeStyle={changeBibStyle}
            onAddEntry={addBibEntry}
            onOpenBibFile={openFile}
          />}

          {sideTab === 'comments' && <CommentsPanel
            activePath={active}
            activeLine={position[0]}
            collaborators={collaborators}
            call={editor.call}
            onJump={jumpToFileLine}
          />}

          {sideTab === 'history' && <HistoryPanel
            activePath={active}
            currentText={source}
            canEdit={canEdit}
            call={editor.call}
            onRestored={(path, text) => {
              setFiles(prev => prev.map(item => item.path === path ? { ...item, text } : item))
              setDirty(prev => {
                const next = new Set(prev)
                next.delete(path)
                return next
              })
              editor.toast(`Restored ${path}`)
            }}
          />}

          {sideTab === 'ai' && aiEnabled && <AiAssistPanel
            activePath={active}
            source={source}
            issues={issues}
            canEdit={canEdit}
            call={editor.call}
            onInsertCode={code => insert(code + '\n')}
            pendingPrompt={pendingAiPrompt}
            onClearPending={() => setPendingAiPrompt(undefined)}
          />}
        </aside>
        <div
          className="pane-splitter"
          role="separator"
          aria-orientation="vertical"
          aria-label="Resize sidebar"
          onPointerDown={startSidebarResize}
          onDoubleClick={() => setSidebarWidth(DEFAULT_SIDEBAR)}
        />
      </>}

      <section
        className="pane source-pane"
        style={mode === 'split' ? { flex: splitRatio } : mode === 'preview' ? { display: 'none' } : undefined}
      >
        {project && <SourceTabs files={files} active={active} dirty={dirty} open={openFile} />}
        {showFind && <FindBar
          source={source}
          canEdit={canEdit}
          onSelect={(start, end) => focusRange(start, end)}
          onReplace={(next, cursor) => {
            update(next)
            focusRange(cursor, cursor)
          }}
          onClose={() => {
            setShowFind(false)
            input.current?.focus()
          }}
        />}
        <SourceEditor
          key={active}
          source={source}
          canEdit={canEdit}
          input={input}
          activeLine={position[0]}
          issues={activeIssues}
          onChange={update}
          onPosition={(next, line, column) => { setOffset(next); setPosition([line, column]) }}
          onShortcut={action => {
            if (action === 'bold') insert('\\textbf{', '}')
            else if (action === 'italic') insert('\\emph{', '}')
            else if (action === 'math') insert('$', '$')
            else if (action === 'find') setShowFind(true)
          }}
        />
      </section>

      {mode === 'split' && <div
        className="pane-splitter"
        role="separator"
        aria-orientation="vertical"
        aria-label="Resize editor and preview"
        onPointerDown={startSplitResize}
        onDoubleClick={() => setSplitRatio(50)}
      />}

      {mode !== 'source' && <section className="pane preview-pane" style={mode === 'split' ? { flex: 100 - splitRatio } : undefined}>
        {!showLog && <div className="pane-tools pdf-tools">
          {pdfPage && pdf ? <div className="tools">
            <ToolbarButton label="Previous page" icon={ChevronUp} disabled={pdfPage[0] <= 1} onClick={() => goToPage(pdfPage[0] - 1)} />
            <span className="page-counter">{pdfPage[0]} / {pdfPage[1]}</span>
            <ToolbarButton label="Next page" icon={ChevronDown} disabled={pdfPage[0] >= pdfPage[1]} onClick={() => goToPage(pdfPage[0] + 1)} />
          </div> : <span>Preview</span>}
          <div className="spacer" />
          <div className="tools">
            <ToolbarButton icon={Minus} label="Zoom out" disabled={zoom <= 60} onClick={() => setZoom(z => Math.max(60, z - 10))} />
            <ToolbarButton label="Fit width" text={zoom + '%'} onClick={() => setZoom(100)} />
            <ToolbarButton icon={Plus} label="Zoom in" disabled={zoom >= 200} onClick={() => setZoom(z => Math.min(200, z + 10))} />
          </div>
        </div>}
        {showLog ? <CompileLog
          log={log}
          issues={issues}
          compiling={compiling}
          aiEnabled={aiEnabled}
          onJump={jumpToFileLine}
          onAskAi={aiEnabled ? askAiForIssue : undefined}
          onCompile={() => void compile()}
          onClose={() => setShowLog(false)}
        /> : <div ref={preview} className="preview-scroll">
          {pdf ? <PdfPreview bytes={pdf.bytes} zoom={zoom} onMeta={(cur, total) => setPdfPage([cur, total])} />
            : <div className="paper-zoom" style={{ zoom: zoom / 100 }}><Preview source={source} /></div>}
        </div>}
      </section>}
    </div>

    {saveError && <div role="alert" className="save-error">{saveError}</div>}

    <footer>
      {project && <span className="path" title={active}>{active}</span>}
      {mode !== 'preview' && <span>Ln {position[0]}, Col {position[1]}</span>}
      <span className="word-count">{wordCount} {wordCount === 1 ? 'word' : 'words'}</span>
      <div className="spacer" />
      <span>{compiler === 'browser' ? 'Browser · pdfLaTeX' : `Server · ${compiler}`}{cached ? ' · Cached' : ''}</span>
      {mode !== 'source' && <>
        <span role="status" className="compile-status">
          {compiling
            ? 'Compiling…'
            : showLog
              ? 'Compile log'
              : errorCount > 0
                ? <StatusChip tone="error" label={`${errorCount} ${errorCount === 1 ? 'error' : 'errors'}`} />
                : pdf
                  ? (pdfUpToDate ? 'PDF up to date' : 'PDF out of date')
                  : 'Quick preview'}
        </span>
      </>}
    </footer>
  </div>
}
