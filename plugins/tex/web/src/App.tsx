import { useEffect, useMemo, useRef, useState } from 'react'
import { Columns2, Eye, FileCode2, ListTree, ExternalLink, Save, Sigma, Heading, Braces } from 'lucide-react'
import { Button, Select, Toolbar, ToolbarDivider, usePluginEditor, postOpenInOverleaf } from '@acloud/plugin-sdk'
import { outline, Preview } from './preview'

type Mode = 'split' | 'source' | 'preview'

export function App() {
  const [source, setSource] = useState('')
  const [mode, setMode] = useState<Mode>(() => window.innerWidth < 700 ? 'source' : 'split')
  const [showOutline, setShowOutline] = useState(() => window.innerWidth >= 900)
  const [snippet, setSnippet] = useState('')
  const input = useRef<HTMLTextAreaElement>(null)
  const current = useRef(source)
  current.current = source
  const editor = usePluginEditor(file => setSource(file.text))
  const canEdit = editor.file?.canEdit ?? false

  useEffect(() => {
    editor.registerSaveHandler(() => editor.saveText(current.current))
  }, [editor])

  const headings = useMemo(() => outline(source), [source])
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
    <Toolbar>
      <div className="brand"><FileCode2 size={19} /><strong>TeX</strong></div>
      <ToolbarDivider />
      <Button variant="text" iconOnly active={mode === 'source'} title="Source" onClick={() => setMode('source')}><Braces size={16} /></Button>
      <Button variant="text" iconOnly active={mode === 'split'} title="Split view" onClick={() => setMode('split')}><Columns2 size={16} /></Button>
      <Button variant="text" iconOnly active={mode === 'preview'} title="Preview" onClick={() => setMode('preview')}><Eye size={16} /></Button>
      <ToolbarDivider />
      <Button variant="text" iconOnly disabled={!canEdit} title="Insert section" onClick={() => insert('\\section{', '}')}><Heading size={16} /></Button>
      <Button variant="text" iconOnly disabled={!canEdit} title="Insert display math" onClick={() => insert('\\[', '\\]')}><Sigma size={16} /></Button>
      <Select aria-label="Insert snippet" className="snippet" value={snippet} disabled={!canEdit} onChange={e => selectSnippet(e.target.value)}>
        <option value="">Snippets</option>
        <option value="section">Section</option>
        <option value="equation">Display equation</option>
        <option value="list">Item list</option>
        <option value="document">Article template</option>
      </Select>
      <div className="spacer" />
      <Button variant="text" compact active={showOutline} onClick={() => setShowOutline(!showOutline)} title="Outline"><ListTree size={15} /> Outline</Button>
      <Button variant="outlined" compact disabled={!canEdit || !editor.dirty || editor.saving} onClick={() => editor.saveText(current.current)}><Save size={14} /> Save</Button>
      <Button variant="tonal" compact title={editor.file?.exportFormat === 'overleaf' ? 'Send a copy to Overleaf' : 'Update a.cloud to enable Overleaf'} disabled={!source.trim() || editor.file?.exportFormat !== 'overleaf'} onClick={() => postOpenInOverleaf(current.current)}><ExternalLink size={14} /> Overleaf</Button>
    </Toolbar>
    <div className="workspace">
      {showOutline && <aside className="outline">
        <div className="panel-title">Document outline</div>
        {headings.length ? headings.map(h => <Button variant="text" key={h.offset} className="outline-link" style={{ paddingLeft: 12 + h.level * 10 }} onClick={() => {
          if (mode === 'preview') setMode('split')
          requestAnimationFrame(() => { input.current?.focus(); input.current?.setSelectionRange(h.offset, h.offset) })
        }}>{h.title}</Button>) : <p>Add a section to navigate your document.</p>}
      </aside>}
      {mode !== 'preview' && <section className="pane source-pane">
        <div className="panel-title">Source <span>LaTeX</span></div>
        <textarea aria-label="LaTeX source" ref={input} value={source} readOnly={!canEdit} spellCheck={false} onChange={e => update(e.target.value)} />
      </section>}
      {mode !== 'source' && <section className="pane preview-pane">
        <div className="panel-title">Local preview <span>Approximate</span></div>
        <div className="preview-scroll"><Preview source={source} /></div>
      </section>}
    </div>
    <footer>Local preview · For full typesetting, send a copy of this file to Overleaf. Other project files stay in Drive.</footer>
  </div>
}
