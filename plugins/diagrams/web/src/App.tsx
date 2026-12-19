import { useEffect, useRef, useState } from 'react'
import { instance } from '@viz-js/viz'
import { Button, Chip, Modal, Select, Toolbar, ToolbarDivider, usePluginEditor, postExportPng } from '@acloud/plugin-sdk'
import { Download, FileCode2, GitBranch, Layers, Maximize2, Minus, Plus, Save } from 'lucide-react'

const templates = {
  Flowchart: 'digraph Flowchart {\n  graph [rankdir=TB, bgcolor="transparent", pad=0.4];\n  node [shape=box, style="rounded,filled", fillcolor="#e8f0fe", color="#6b8fc9", fontname="Helvetica", fontcolor="#183153"];\n  edge [color="#7187a6", arrowsize=0.8];\n\n  start [label="Start", shape=oval, fillcolor="#d9ead3"];\n  process [label="Process request"];\n  decision [label="Valid?", shape=diamond, fillcolor="#fff2cc"];\n  finish [label="Complete", shape=oval, fillcolor="#d9ead3"];\n  retry [label="Review input", fillcolor="#fce8e6"];\n\n  start -> process -> decision;\n  decision -> finish [label="Yes"];\n  decision -> retry [label="No"];\n  retry -> process;\n}\n',
  'System architecture': 'digraph Architecture {\n  graph [rankdir=LR, bgcolor="transparent", pad=0.4];\n  node [shape=box, style="rounded,filled", fillcolor="#e8f0fe", color="#6b8fc9", fontname="Helvetica"];\n  edge [color="#7187a6"];\n  client [label="Client"];\n  api [label="API service"];\n  db [label="Database", shape=cylinder, fillcolor="#d9ead3"];\n  client -> api [label="HTTPS"];\n  api -> db [label="Query"];\n}\n',
  'Directed graph': 'digraph Graph {\n  graph [bgcolor="transparent", pad=0.4];\n  node [shape=circle, style=filled, fillcolor="#e8f0fe", color="#6b8fc9"];\n  edge [color="#7187a6"];\n  A -> B;\n  A -> C;\n  B -> D;\n  C -> D;\n}\n',
}
type Template = keyof typeof templates
type Engine = 'dot' | 'neato' | 'circo' | 'fdp' | 'twopi'
type Viz = Awaited<ReturnType<typeof instance>>

export function App() {
  const [source, setSource] = useState('')
  const [engine, setEngine] = useState<Engine>('dot')
  const [viz, setViz] = useState<Viz | null>(null)
  const [svg, setSvg] = useState('')
  const [error, setError] = useState('')
  const [template, setTemplate] = useState<Template>('Flowchart')
  const [showTemplates, setShowTemplates] = useState(false)
  const [zoom, setZoom] = useState(100)
  const [exporting, setExporting] = useState(false)
  const sourceRef = useRef(source)
  const imageRef = useRef<HTMLImageElement>(null)
  const linesRef = useRef<HTMLDivElement>(null)
  sourceRef.current = source
  const editor = usePluginEditor((file) => {
    setSource(file.text)
  })

  useEffect(() => {
    let active = true
    void instance().then((value) => { if (active) setViz(value) }).catch((reason: unknown) => {
      if (active) setError(String(reason))
    })
    return () => { active = false }
  }, [])

  useEffect(() => {
    if (!viz) return
    const timer = window.setTimeout(() => {
      if (!source.trim()) {
        setSvg('')
        setError('')
        return
      }
      try {
        const rendered = viz.renderString(source, { format: 'svg', engine })
        setSvg(rendered)
        setError('')
      } catch (reason) {
        setError(reason instanceof Error ? reason.message : String(reason))
        setSvg('')
      }
    }, 350)
    return () => window.clearTimeout(timer)
  }, [source, engine, viz])

  useEffect(() => {
    editor.registerSaveHandler(() => {
      if (editor.file?.canEdit) editor.saveText(sourceRef.current)
    })
  }, [editor.registerSaveHandler, editor.saveText, editor.file])

  const update = (value: string) => {
    setSource(value)
    editor.setDirty(true)
  }

  const changeEngine = (value: Engine) => {
    setEngine(value)
  }

  const exportPng = async () => {
    const image = imageRef.current
    if (!image?.complete || !image.naturalWidth || !svg || error) return
    setExporting(true)
    try {
      const canvas = document.createElement('canvas')
      const scale = Math.min(2, 4096 / Math.max(image.naturalWidth, image.naturalHeight))
      canvas.width = Math.max(1, Math.round(image.naturalWidth * scale))
      canvas.height = Math.max(1, Math.round(image.naturalHeight * scale))
      const context = canvas.getContext('2d')
      if (!context) throw new Error('Canvas is unavailable')
      context.fillStyle = '#ffffff'
      context.fillRect(0, 0, canvas.width, canvas.height)
      context.drawImage(image, 0, 0, canvas.width, canvas.height)
      const blob = await new Promise<Blob>((resolve, reject) => canvas.toBlob((value) => value ? resolve(value) : reject(new Error('PNG encoding failed')), 'image/png'))
      postExportPng(new Uint8Array(await blob.arrayBuffer()))
    } catch (reason) {
      editor.toast(reason instanceof Error ? reason.message : 'PNG export failed')
    } finally {
      setExporting(false)
    }
  }

  return (
    <div className="ac-app ac-col diagram-app">
      <Toolbar>
        <div className="diagram-brand"><GitBranch size={19} /><strong>Graphviz</strong></div>
        <ToolbarDivider />
        <Button variant="text" disabled={!editor.file?.canEdit} onClick={() => setShowTemplates(true)}><Layers size={15} /> Templates</Button>
        <Select aria-label="Layout engine" value={engine} onChange={(event) => changeEngine(event.target.value as Engine)}>
          {(['dot', 'neato', 'circo', 'fdp', 'twopi'] as Engine[]).map((name) => <option key={name} value={name}>{name}</option>)}
        </Select>
        <div className="diagram-spacer" />
        <Button variant="outlined" title={editor.file?.exportFormat === 'png' ? 'Download image' : 'Update a.cloud to enable PNG export'} disabled={!svg || !!error || exporting || editor.file?.exportFormat !== 'png'} onClick={() => void exportPng()}><Download size={15} /> Export PNG</Button>
        <Button variant="filled" disabled={!editor.file?.canEdit || !editor.dirty || editor.saving} onClick={() => editor.saveText(sourceRef.current)}><Save size={15} /> Save</Button>
      </Toolbar>
      <div className="diagram-workspace">
        <section className="diagram-source">
          <div className="diagram-heading"><FileCode2 size={16} /><strong>DOT source</strong><div className="diagram-spacer" /><Chip>Graphviz</Chip></div>
          <div className="diagram-code">
            <div ref={linesRef} className="diagram-lines" aria-hidden="true">{source.split('\n').map((_, index) => <div key={index}>{index + 1}</div>)}</div>
            <textarea aria-label="DOT source" value={source} readOnly={!editor.file?.canEdit} spellCheck={false} onScroll={(event) => { if (linesRef.current) linesRef.current.scrollTop = event.currentTarget.scrollTop }} onChange={(event) => update(event.target.value)} />
          </div>
        </section>
        <section className="diagram-preview">
          <div className="diagram-heading"><GitBranch size={16} /><strong>Live preview</strong><div className="diagram-spacer" /><Chip tone={error ? 'danger' : 'success'}>{error ? 'Syntax error' : viz ? 'Local render' : 'Loading'}</Chip></div>
          <div className="diagram-stage">
            {error ? <div className="diagram-error" role="alert"><strong>Unable to render diagram</strong><pre>{error}</pre></div> :
              svg ? <img ref={imageRef} alt="Graphviz diagram preview" src={'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg)} style={{ width: zoom === 100 ? undefined : zoom + '%', maxWidth: zoom > 100 ? 'none' : undefined, maxHeight: zoom > 100 ? 'none' : undefined }} /> :
                <div className="ac-muted">{viz ? 'Enter DOT source to preview a diagram.' : 'Loading Graphviz…'}</div>}
          </div>
          <div className="diagram-zoom">
            <Button variant="text" iconOnly aria-label="Zoom out" disabled={zoom <= 50} onClick={() => setZoom(Math.max(50, zoom - 25))}><Minus size={15} /></Button>
            <span>{zoom}%</span>
            <Button variant="text" iconOnly aria-label="Zoom in" disabled={zoom >= 200} onClick={() => setZoom(Math.min(200, zoom + 25))}><Plus size={15} /></Button>
            <Button variant="text" iconOnly aria-label="Reset zoom" onClick={() => setZoom(100)}><Maximize2 size={15} /></Button>
          </div>
        </section>
      </div>
      {showTemplates && <Modal title="Choose a diagram template" onClose={() => setShowTemplates(false)} actions={<>
        <Button variant="text" onClick={() => setShowTemplates(false)}>Cancel</Button>
        <Button variant="filled" onClick={() => { update(templates[template]); setShowTemplates(false) }}>Replace source</Button>
      </>}>
        <p className="ac-muted">Choose a starting point. Applying it replaces the current source.</p>
        <Select aria-label="Diagram template" value={template} onChange={(event) => setTemplate(event.target.value as Template)}>
          {Object.keys(templates).map((name) => <option key={name}>{name}</option>)}
        </Select>
      </Modal>}
    </div>
  )
}
