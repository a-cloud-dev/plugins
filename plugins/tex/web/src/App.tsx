import { useEffect, useMemo, useRef, useState } from 'react'
import { Columns2, Eye, ListTree, ExternalLink, Sigma, Heading, Braces, PanelLeft, Minus, Plus, Play, Download, FileText } from 'lucide-react'
import { Button, Select, Toolbar, ToolbarButton, RowButton, SegmentedControl, ToolbarDivider, usePluginEditor, postOpenInOverleaf, postExportPdf } from '@acloud/plugin-sdk'
import { outline, Preview } from './preview'
import { SourceEditor } from './SourceEditor'
import { PdfPreview } from './PdfPreview'
import { compileTex } from './compile'

type Mode = 'split' | 'source' | 'preview'

export function App() {
  const [source, setSource] = useState('')
  const [mode, setMode] = useState<Mode>(() => window.innerWidth < 700 ? 'source' : 'split')
  const [showOutline, setShowOutline] = useState(() => window.innerWidth >= 900)
  const [pdf, setPdf] = useState<{ bytes: Uint8Array; source: string } | null>(null)
  const [compiling, setCompiling] = useState(false)
  const [log, setLog] = useState('')
  const [showLog, setShowLog] = useState(false)
  const job = useRef<ReturnType<typeof compileTex> | null>(null)
  const [offset, setOffset] = useState(0)
  const [position, setPosition] = useState([1, 1])
  const [zoom, setZoom] = useState(100)
  const [snippet, setSnippet] = useState('')
  const input = useRef<HTMLTextAreaElement>(null)
  const current = useRef(source)
  current.current = source
  const editor = usePluginEditor(file => setSource(file.text))
  const canEdit = editor.file?.canEdit ?? false

  useEffect(() => {
    editor.registerSaveHandler(() => editor.saveText(current.current))
  }, [editor])

  useEffect(() => () => { job.current?.cancel() }, [])

  const compile = async () => {
    if (job.current) return
    const snapshot = current.current
    if (mode === 'source') setMode(window.innerWidth < 700 ? 'preview' : 'split')
    setCompiling(true)
    try {
      const task = compileTex(snapshot)
      job.current = task
      const result = await task.result
      setLog(result.log)
      if (result.ok && result.pdf) {
        setPdf({ bytes: result.pdf, source: snapshot })
        setShowLog(false)
      } else setShowLog(true)
    } catch (error) {
      setLog(String(error))
      setShowLog(true)
    } finally {
      job.current = null
      setCompiling(false)
    }
  }

  useEffect(() => {
    const shortcut = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key === 'Enter' && source.trim()) {
        event.preventDefault()
        void compile()
      }
    }
    window.addEventListener('keydown', shortcut)
    return () => window.removeEventListener('keydown', shortcut)
  })

  const jumpTo = (at: number) => {
    if (mode === 'preview') setMode(window.innerWidth < 700 ? 'source' : 'split')
    setOffset(at)
    requestAnimationFrame(() => {
      const field = input.current
      if (!field) return
      field.focus()
      field.setSelectionRange(at, at)
      field.scrollTop = Math.max(0, (current.current.slice(0, at).split('\n').length - 3) * 22)
      field.scrollLeft = 0
    })
  }

  const jumpToError = () => {
    const line = Number(log.match(/(?:^|\n)l\.(\d+)/)?.[1] ?? 0)
    if (!line) return
    const at = current.current.split('\n').slice(0, line - 1).reduce((sum, text) => sum + text.length + 1, 0)
    jumpTo(at)
  }

  const headings = useMemo(() => outline(source), [source])
  const activeHeading = headings.filter(h => h.offset <= offset).at(-1)?.offset
  const update = (value: string) => {
    setSource(value)
    editor.setDirty(true)
  }

  const insert = (before: string, after = '') => {
    if (!canEdit) return
    const el = input.current
    const start = el?.selectionStart ?? source.length
    const end = el?.selectionEnd ?? start
    update(source.slice(0, start) + before + source.slice(start, end) + after + source.slice(end))
    if (mode === 'preview') setMode('split')
    requestAnimationFrame(() => {
      input.current?.focus()
      input.current?.setSelectionRange(start + before.length, end + before.length)
    })
  }

  const selectSnippet = (value: string) => {
    if (value === 'section') insert('\\section{', '}')
    if (value === 'equation') insert('\n\\[\n', '\n\\]\n')
    if (value === 'list') insert('\n\\begin{itemize}\n\\item ', '\n\\end{itemize}\n')
    if (value === 'document') insert('\\documentclass{article}\n\\usepackage{amsmath}\n\\begin{document}\n', '\n\\end{document}\n')
    setSnippet('')
  }

  return <div className="ac-app ac-col tex-app">
    <Toolbar label="LaTeX">
      <ToolbarButton label="Document outline" icon={PanelLeft} pressed={showOutline} onClick={() => setShowOutline(v => !v)} />
      <SegmentedControl<Mode> label="Workspace" value={mode} onChange={setMode} items={[
        { id: 'source', icon: Braces, label: 'Source' },
        { id: 'split', icon: Columns2, label: 'Split' },
        { id: 'preview', icon: Eye, label: 'Preview' },
      ]} />
      <ToolbarDivider />
      <ToolbarButton disabled={!canEdit} label="Insert section" icon={Heading} onClick={() => insert('\\section{', '}')} />
      <ToolbarButton disabled={!canEdit} label="Insert display math" icon={Sigma} onClick={() => insert('\\[', '\\]')} />
      <Select aria-label="Insert snippet" className="snippet" value={snippet} disabled={!canEdit} onChange={e => selectSnippet(e.target.value)}>
        <option value="">Snippets</option>
        <option value="section">Section</option>
        <option value="equation">Display equation</option>
        <option value="list">Item list</option>
        <option value="document">Article template</option>
      </Select>
      <div className="spacer" />
      <Button variant="outlined" compact title="Send a copy to Overleaf" disabled={!source.trim() || editor.file?.exportFormat !== 'overleaf'} onClick={() => postOpenInOverleaf(current.current)}><ExternalLink size={14} /> Overleaf</Button>
      <Button variant="filled" compact title="Compile PDF (Ctrl or ⌘ + Enter)" disabled={!source.trim() || compiling} onClick={() => void compile()}><Play size={14} /> {compiling ? 'Compiling…' : 'Compile PDF'}</Button>
    </Toolbar>
    <div className="workspace">
      {showOutline && <aside className="outline">
        <div className="panel-title"><ListTree size={15} /> Outline</div>
        {headings.length ? headings.map(h => <RowButton key={h.offset} aria-current={activeHeading === h.offset ? 'location' : undefined}
          className={activeHeading === h.offset ? 'bg-selected text-selected-foreground' : ''}
          style={{ paddingLeft: 8 + Math.max(0, h.level - 1) * 14 }} onClick={() => jumpTo(h.offset)}>
          <span className="outline-title">{h.title}</span>
        </RowButton>) : <p>Add a section to navigate your document.</p>}
      </aside>}
      {mode !== 'preview' && <section className="pane source-pane">
        <div className="panel-title"><FileText size={14} /> {editor.file?.name}</div>
        <SourceEditor source={source} canEdit={canEdit} input={input} onChange={update} onPosition={(next, line, column) => { setOffset(next); setPosition([line, column]) }} />
      </section>}
      {mode !== 'source' && <section className="pane preview-pane">
        <div className="panel-title preview-title">
          <span>{showLog ? 'Compile log' : pdf ? (pdf.source === source ? 'PDF' : 'PDF · Out of date') : 'Quick preview'}</span>
          <div className="spacer" />
          {compiling && <Button variant="text" compact onClick={() => job.current?.cancel()}>Cancel</Button>}
          <ToolbarButton icon={FileText} label="Compile log" pressed={showLog} onClick={() => setShowLog(v => !v)} />
          <ToolbarButton icon={Minus} label="Zoom out" disabled={zoom <= 60} onClick={() => setZoom(z => z - 10)} />
          <Button variant="text" compact title="Fit width" onClick={() => setZoom(100)}>{zoom}%</Button>
          <ToolbarButton icon={Plus} label="Zoom in" disabled={zoom >= 180} onClick={() => setZoom(z => z + 10)} />
          <ToolbarButton icon={Download} label="Export compiled PDF" disabled={!pdf || pdf.source !== source || editor.file?.exportFormat !== 'overleaf'} onClick={() => { if (pdf) postExportPdf(pdf.bytes) }} />
        </div>
        {showLog ? <div className="compile-log">
          {log.match(/(?:^|\n)l\.(\d+)/) && <Button variant="outlined" compact onClick={jumpToError}>Go to line {log.match(/(?:^|\n)l\.(\d+)/)?.[1]}</Button>}
          <pre>{log || 'Compile the document to see the log.'}</pre>
        </div> : <div className="preview-scroll">
          {pdf ? <PdfPreview bytes={pdf.bytes} zoom={zoom} /> : <div className="paper-zoom" style={{ zoom: zoom / 100 }}><Preview source={source} /></div>}
        </div>}
      </section>}
    </div>
    <footer><span>LaTeX</span><span>Ln {position[0]}, Col {position[1]}</span><div className="spacer" /><span>{pdf ? (pdf.source === source ? 'PDF compiled locally' : 'PDF out of date') : 'Quick preview · Approximate'}</span></footer>
  </div>
}
