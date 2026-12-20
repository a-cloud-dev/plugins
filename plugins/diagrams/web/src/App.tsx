import { Textarea } from '@acloud/plugin-sdk'
import { useEffect, useRef, useState } from 'react'
import { instance } from '@viz-js/viz'
import { Button, Frame, Modal, RowButton, Select, Toolbar, ToolbarButton, usePluginEditor, postExportPng } from '@acloud/plugin-sdk'
import { Download, FileCode2, GitBranch, Layers, Maximize2, Minus, Plus, Radio, SlidersHorizontal } from 'lucide-react'

const templates = {
  Flowchart: 'digraph Flowchart {\n  graph [rankdir=TB, bgcolor="transparent", pad=0.4];\n  node [shape=box, style="rounded,filled", fillcolor="#e8f0fe", color="#6b8fc9", fontname="Helvetica", fontcolor="#183153"];\n  edge [color="#7187a6", arrowsize=0.8];\n\n  start [label="Start", shape=oval, fillcolor="#d9ead3"];\n  process [label="Process request"];\n  decision [label="Valid?", shape=diamond, fillcolor="#fff2cc"];\n  finish [label="Complete", shape=oval, fillcolor="#d9ead3"];\n  retry [label="Review input", fillcolor="#fce8e6"];\n\n  start -> process -> decision;\n  decision -> finish [label="Yes"];\n  decision -> retry [label="No"];\n  retry -> process;\n}\n',
  'System architecture': 'digraph Architecture {\n  graph [rankdir=LR, bgcolor="transparent", pad=0.4];\n  node [shape=box, style="rounded,filled", fillcolor="#e8f0fe", color="#6b8fc9", fontname="Helvetica"];\n  edge [color="#7187a6"];\n  client [label="Client"];\n  api [label="API service"];\n  db [label="Database", shape=cylinder, fillcolor="#d9ead3"];\n  client -> api [label="HTTPS"];\n  api -> db [label="Query"];\n}\n',
  'Directed graph': 'digraph Graph {\n  graph [bgcolor="transparent", pad=0.4];\n  node [shape=circle, style=filled, fillcolor="#e8f0fe", color="#6b8fc9"];\n  edge [color="#7187a6"];\n  A -> B;\n  A -> C;\n  B -> D;\n  C -> D;\n}\n',
}
type Template = keyof typeof templates
type Engine = 'dot' | 'neato' | 'circo' | 'fdp' | 'twopi'
type Viz = Awaited<ReturnType<typeof instance>>

function TemplateArt({ name }: { name: Template }) {
  const horizontal = name === 'System architecture'
  const diamond = name === 'Directed graph'
  const points = horizontal ? [[20, 42], [72, 42], [124, 42]] : diamond ? [[72, 13], [32, 43], [112, 43], [72, 73]] : [[72, 12], [72, 42], [72, 73], [122, 42]]
  const edges = horizontal ? [[0, 1], [1, 2]] : diamond ? [[0, 1], [0, 2], [1, 3], [2, 3]] : [[0, 1], [1, 2], [1, 3]]
  return <svg viewBox="0 0 144 88" aria-hidden="true">
    {edges.map(([a, b]) => <path key={a + '-' + b} d={'M' + points[a].join(' ') + ' L' + points[b].join(' ')} stroke="currentColor" strokeWidth="1.5" fill="none" />)}
    {points.map(([x, y], i) => <rect key={i} x={x - 15} y={y - 8} width="30" height="16" rx={i === 0 ? 8 : 4} className={i === 0 ? 'art-start' : 'art-node'} />)}
  </svg>
}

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
        <ToolbarButton label="Templates" icon={Layers} text="Templates" disabled={!editor.file?.canEdit} onClick={() => setShowTemplates(true)} />
        <div className="diagram-engine"><SlidersHorizontal size={15} />
          <Select aria-label="Layout engine" value={engine} onChange={(event) => changeEngine(event.target.value as Engine)}>
            {(['dot', 'neato', 'circo', 'fdp', 'twopi'] as Engine[]).map((name) => <option key={name} value={name}>{name}</option>)}
          </Select>
        </div>
        <div className="diagram-spacer" />
        <ToolbarButton label="Export PNG" text="Export PNG" icon={Download} disabled={!svg || !!error || exporting || editor.file?.exportFormat !== 'png'} onClick={() => void exportPng()} />
      </Toolbar>
      <div className="diagram-workspace">
        <section className="diagram-source">
          <div className="diagram-heading"><FileCode2 size={16} /><strong>DOT source</strong><div className="diagram-spacer" /><span className="diagram-meta">{source.split('\n').length} lines</span></div>
          <div className="diagram-code">
            <div ref={linesRef} className="diagram-lines" aria-hidden="true">{source.split('\n').map((_, index) => <div key={index}>{index + 1}</div>)}</div>
            <div className="diagram-editor">
              <Textarea aria-label="DOT source" value={source} readOnly={!editor.file?.canEdit} spellCheck={false} wrap="off" onScroll={(event) => {
                if (linesRef.current) linesRef.current.scrollTop = event.currentTarget.scrollTop
              }} onChange={(event) => update(event.target.value)} />
            </div>
          </div>
        </section>
        <section className="diagram-preview">
          <div className="diagram-heading"><GitBranch size={16} /><strong>Canvas</strong><div className="diagram-spacer" /><span className="diagram-live"><Radio size={13} /> {error ? 'Render error' : viz ? 'Live preview' : 'Loading'}</span></div>
          <div className="diagram-stage">
            {error ? <div className="diagram-error" role="alert"><strong>Unable to render diagram</strong><pre>{error}</pre></div> :
              svg ? <img ref={imageRef} alt="Graphviz diagram preview" src={'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg)} style={{ width: zoom === 100 ? undefined : zoom + '%', maxWidth: zoom > 100 ? 'none' : undefined, maxHeight: zoom > 100 ? 'none' : undefined }} /> :
                <div className="ac-muted">{viz ? 'Enter DOT source to preview a diagram.' : 'Loading Graphviz…'}</div>}
          </div>
          <Frame tone="elevated" className="diagram-zoom">
            <ToolbarButton label="Zoom out" icon={Minus} disabled={zoom <= 50} onClick={() => setZoom(Math.max(50, zoom - 25))} />
            <span>{zoom}%</span>
            <ToolbarButton label="Zoom in" icon={Plus} disabled={zoom >= 200} onClick={() => setZoom(Math.min(200, zoom + 25))} />
            <i />
            <ToolbarButton label="Fit to canvas" icon={Maximize2} onClick={() => setZoom(100)} />
          </Frame>
        </section>
      </div>
      {showTemplates && <Modal title="Choose a diagram template" onClose={() => setShowTemplates(false)} actions={<>
        <Button variant="text" onClick={() => setShowTemplates(false)}>Cancel</Button>
        <Button variant="filled" onClick={() => { update(templates[template]); setShowTemplates(false) }}>Replace source</Button>
      </>}>
        <p className="diagram-template-description">Choose a starting point. Applying it replaces the current source.</p>
        <div className="diagram-templates">
          {(Object.keys(templates) as Template[]).map((name) => <Frame key={name} tone={name === template ? "selected" : "card"}><RowButton aria-pressed={name === template} className="diagram-template-row" onClick={() => setTemplate(name)}>
            <TemplateArt name={name} /><strong>{name}</strong>
          </RowButton></Frame>)}
        </div>
      </Modal>}
    </div>
  )
}
