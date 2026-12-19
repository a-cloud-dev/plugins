import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import {
  AlertCircle,
  AlertTriangle,
  Bold,
  BookMarked,
  Braces,
  Check,
  Columns2,
  Download,
  Ellipsis,
  ExternalLink,
  Eye,
  FileText,
  Heading,
  Image as ImageIcon,
  Italic,
  Link2,
  List,
  ListOrdered,
  ListTree,
  Minus,
  PanelLeft,
  Play,
  Plus,
  Search,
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
import { CompileLog } from './CompileLog'
import { FindBar } from './FindBar'
import { PdfPreview } from './PdfPreview'
import { ProjectTree } from './ProjectTree'
import { SourceEditor } from './SourceEditor'
import { compileTex, disposeCompiler } from './compile'
import { countProjectWords, parseCompileLog } from './logParser'
import { outline, Preview } from './preview'

type Mode = 'split' | 'source' | 'preview'

const DEFAULT_SIDEBAR = 240
const MIN_SIDEBAR = 180
const MAX_SIDEBAR = 380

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
  const [sidebarWidth, setSidebarWidth] = useState(DEFAULT_SIDEBAR)
  const [splitRatio, setSplitRatio] = useState(50)
  const [showFind, setShowFind] = useState(false)
  const [autoCompile, setAutoCompile] = useState(false)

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
    if (loaded.project) {
      setAutoCompile(true)
    }
  })

  const project = editor.file?.project
  const canEdit = Boolean(editor.file?.canEdit && file?.canEdit)
  const latest = useRef(files)
  latest.current = files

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

  const openFile = useCallback((path: string) => {
    setActive(path)
    setPosition([1, 1])
    setOffset(0)
    if (mode === 'preview') setMode(window.innerWidth < 720 ? 'source' : 'split')
    if (window.innerWidth < 720) setShowSidebar(false)
  }, [mode])

  const addFile = async (path: string) => {
    const added = await editor.call<ProjectSource>('tex:add', { path })
    setFiles(previous => [...previous, added])
    openFile(added.path)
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

  const compile = useCallback(async (overrideMain?: string) => {
    if (job.current) return
    const targetMain = overrideMain ?? mainFile
    const snapshot = latest.current
    const targetSource = snapshot.find(item => item.path === targetMain)?.text ?? ''
    if (!targetSource.trim()) return
    if (mode === 'source') setMode(window.innerWidth < 720 ? 'preview' : 'split')
    setCompiling(true)
    try {
      const task = compileTex(snapshot.map(item => [item.path, item.text]), targetMain)
      job.current = task
      const result = await task.result
      setLog(result.log)
      if (result.ok && result.pdf) {
        setPdf({ bytes: result.pdf, files: snapshot, main: targetMain, durationMs: result.durationMs })
        setShowLog(false)
      } else {
        setShowLog(true)
      }
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error)
      if (message !== 'Compilation cancelled') {
        setLog(message)
        setShowLog(true)
      }
    } finally {
      job.current = null
      setCompiling(false)
    }
  }, [mainFile, mode])

  useEffect(() => {
    if (!autoCompile || !mainSource.trim()) return
    if (pdf && pdf.files === files && pdf.main === mainFile) return
    const delay = pdf ? 1100 : 350
    const timer = window.setTimeout(() => {
      void compile()
    }, delay)
    return () => window.clearTimeout(timer)
  }, [autoCompile, files, mainFile, mainSource, pdf, compile])

  useEffect(() => {
    const shortcut = (event: KeyboardEvent) => {
      const mod = event.ctrlKey || event.metaKey
      if (mod && event.key === 'Enter' && mainSource.trim()) {
        event.preventDefault()
        void compile()
      } else if (mod && event.key.toLowerCase() === 'f') {
        event.preventDefault()
        if (mode === 'preview') setMode('split')
        setShowFind(true)
      }
    }
    window.addEventListener('keydown', shortcut)
    return () => window.removeEventListener('keydown', shortcut)
  }, [compile, mainSource, mode])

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
      field.scrollTop = Math.max(0, (lines.length - 4) * 22)
      field.scrollLeft = 0
    })
  }, [mode])

  const jumpToFileOffset = useCallback((targetPath: string, at: number) => {
    if (targetPath !== active) {
      setActive(targetPath)
      requestAnimationFrame(() => focusRange(at, at))
    } else {
      focusRange(at, at)
    }
  }, [active, focusRange])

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
    if (!project || texFiles.length <= 1) {
      return outline(source).map(item => ({ ...item, file: active }))
    }
    const order = new Map<string, number>([[mainFile, 0]])
    const mainDoc = texFiles.find(item => item.path === mainFile)?.text ?? ''
    let rank = 1
    for (const match of mainDoc.matchAll(/\\(?:input|include)\{([^{}\n]+)\}/g)) {
      const raw = match[1].trim()
      const candidate = raw.endsWith('.tex') ? raw : raw + '.tex'
      if (!order.has(candidate)) order.set(candidate, rank++)
    }
    const ordered = [...texFiles].sort((a, b) => {
      const ra = order.get(a.path) ?? Number.MAX_SAFE_INTEGER
      const rb = order.get(b.path) ?? Number.MAX_SAFE_INTEGER
      return ra !== rb ? ra - rb : a.path.localeCompare(b.path)
    })
    return ordered.flatMap(item => outline(item.text).map(h => ({ ...h, file: item.path })))
  }, [files, project, source, active, mainFile])

  const activeHeadingKey = useMemo(() => {
    const inActive = projectHeadings.filter(h => h.file === active && h.offset <= offset)
    const last = inActive.at(-1)
    return last ? `${last.file}:${last.offset}` : undefined
  }, [projectHeadings, active, offset])

  const wordCount = useMemo(() => countProjectWords(files), [files])

  const update = useCallback((value: string) => {
    setFiles(previous => previous.map(item => item.path === active ? { ...item, text: value } : item))
    if (project) setDirty(previous => new Set(previous).add(active))
    editor.setDirty(true)
  }, [active, editor, project])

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
    setFiles(previous => previous.map(item => item.path === mainFile ? { ...item, text: nextText } : item))
    if (project) setDirty(previous => new Set(previous).add(mainFile))
    editor.setDirty(true)
    editor.toast(`Added \\input{${refPath}} to ${mainFile}`)
  }, [files, mainFile, project, editor])

  const selectSnippet = (value: string) => {
    if (value === 'section') insert('\\section{', '}\n')
    else if (value === 'subsection') insert('\\subsection{', '}\n')
    else if (value === 'equation') insert('\n\\[\n  ', '\n\\]\n')
    else if (value === 'align') insert('\n\\begin{align}\n  a &= b \\\\\n  ', '\n\\end{align}\n')
    else if (value === 'list') insert('\n\\begin{itemize}\n  \\item ', '\n\\end{itemize}\n')
    else if (value === 'enum') insert('\n\\begin{enumerate}\n  \\item ', '\n\\end{enumerate}\n')
    else if (value === 'table') insert('\n\\begin{table}[h]\n\\centering\n\\begin{tabular}{lc}\n\\hline\nColumn A & Column B \\\\\n\\hline\nItem & ', ' \\\\\n\\hline\n\\end{tabular}\n\\caption{Table caption.}\n\\end{table}\n')
    else if (value === 'figure') insert('\n\\begin{figure}[h]\n\\centering\n% \\includegraphics[width=0.8\\linewidth]{figure}\n\\caption{', '}\n\\label{fig:example}\n\\end{figure}\n')
    else if (value === 'cite') insert('\\cite{', '}')
    else if (value === 'ref') insert('\\ref{', '}')
    else if (value === 'footnote') insert('\\footnote{', '}')
    else if (value === 'document') insert('\\documentclass{article}\n\\usepackage{amsmath}\n\\begin{document}\n', '\n\\end{document}\n')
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
      const leftOffset = showSidebar ? sidebarWidth : 0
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

  const texCandidates = useMemo(() => files.filter(item => /\.(?:tex|ltx)$/i.test(item.path)), [files])
  const pdfUpToDate = Boolean(pdf && pdf.files === files && pdf.main === mainFile)

  return <div className="ac-app ac-col tex-app">
    <Toolbar label="LaTeX">
      <div className="tools source-tools">
        <ToolbarButton label="Toggle file tree & outline" icon={PanelLeft} pressed={showSidebar} onClick={() => setShowSidebar(v => !v)} />
        <ToolbarDivider />
        <Menu restoreFocus={false} trigger={<ToolbarButton label="Insert" text="Insert" menu icon={Plus} disabled={!canEdit} />} entries={[
          { id: 'section', icon: Heading, label: 'Section', onSelect: () => selectSnippet('section') },
          { id: 'subsection', icon: Heading, label: 'Subsection', onSelect: () => selectSnippet('subsection') },
          { id: 'equation', icon: Sigma, label: 'Display equation', onSelect: () => selectSnippet('equation') },
          { id: 'align', icon: Sigma, label: 'Aligned equations', onSelect: () => selectSnippet('align') },
          { id: 'table', icon: Table2, label: 'Table', onSelect: () => selectSnippet('table') },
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
          <ToolbarButton disabled={!canEdit} label="Insert citation" icon={BookMarked} onClick={() => selectSnippet('cite')} />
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
        {compiling ? <Button variant="outlined" compact onClick={() => job.current?.cancel()}>Cancel</Button> :
          <Button variant="filled" compact title="Compile PDF (Ctrl or ⌘ + Enter)" disabled={!mainSource.trim()} onClick={() => void compile()}>
            <Play size={14} /> Compile PDF
          </Button>}
        <Menu
          align="end"
          trigger={<ToolbarButton label="Compiler settings" icon={Settings2} />}
          entries={[
            {
              id: 'auto',
              icon: autoCompile ? Check : Sparkles,
              label: autoCompile ? 'Auto-compile: On' : 'Auto-compile: Off',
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

    <div className="workspace" ref={workspaceRef}>
      {showSidebar && <>
        <aside className="outline" style={{ width: sidebarWidth }}>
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
            onAdd={editor.file?.canEdit ? addFile : undefined}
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

      {mode !== 'preview' && <section
        className="pane source-pane"
        style={mode === 'split' ? { flex: `0 0 ${splitRatio}%` } : undefined}
      >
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
      </section>}

      {mode === 'split' && <div
        className="pane-splitter"
        role="separator"
        aria-orientation="vertical"
        aria-label="Resize editor and preview"
        onPointerDown={startSplitResize}
        onDoubleClick={() => setSplitRatio(50)}
      />}

      {mode !== 'source' && <section className="pane preview-pane">
        {showLog ? <CompileLog
          log={log}
          issues={issues}
          compiling={compiling}
          onJump={jumpToFileLine}
          onCompile={() => void compile()}
          onClose={() => setShowLog(false)}
        /> : <div className="preview-scroll">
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
      {mode !== 'source' && <>
        <span role="status" className="compile-status">
          {compiling
            ? 'Compiling…'
            : showLog
              ? 'Compile log'
              : errorCount > 0
                ? <StatusChip tone="error" label={`${errorCount} ${errorCount === 1 ? 'error' : 'errors'}`} />
                : pdf
                  ? (pdfUpToDate ? `PDF up to date (${pdf.durationMs} ms)` : 'PDF out of date')
                  : 'Quick preview'}
        </span>
        {!showLog && pdfPage && pdfPage[1] > 1 && <span className="page-counter">Page {pdfPage[0]} / {pdfPage[1]}</span>}
        {!showLog && <div className="tools">
          <ToolbarButton icon={Minus} label="Zoom out" disabled={zoom <= 60} onClick={() => setZoom(z => Math.max(60, z - 10))} />
          <ToolbarButton label="Fit width" text={zoom + '%'} onClick={() => setZoom(100)} />
          <ToolbarButton icon={Plus} label="Zoom in" disabled={zoom >= 200} onClick={() => setZoom(z => Math.min(200, z + 10))} />
        </div>}
      </>}
    </footer>
  </div>
}
