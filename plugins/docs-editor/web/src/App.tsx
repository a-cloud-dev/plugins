import { useEffect, useMemo, useRef, useState } from 'react'
import {
  AlignCenter,
  AlignLeft,
  AlignRight,
  Bold,
  Italic,
  Plus,
  Trash2,
  Underline,
  ZoomIn,
  ZoomOut,
} from 'lucide-react'
import {
  Button,
  Chip,
  Select,
  Toolbar,
  ToolbarDivider,
  usePluginEditor,
  type ZipEntries,
} from '@acloud/plugin-sdk'
import { readDocx, writeDocx, type DocBlock } from './docx'

const BLOCK_STYLES: Record<DocBlock['style'], { fontSize: number; fontWeight: number; margin: string }> = {
  Normal: { fontSize: 15, fontWeight: 400, margin: '6px 0' },
  Heading1: { fontSize: 28, fontWeight: 700, margin: '18px 0 8px' },
  Heading2: { fontSize: 21, fontWeight: 600, margin: '14px 0 6px' },
  Heading3: { fontSize: 17, fontWeight: 600, margin: '10px 0 4px' },
}

export function App() {
  const [entries, setEntries] = useState<ZipEntries>({})
  const [blocks, setBlocks] = useState<DocBlock[]>([{ id: 'b-1', style: 'Normal', text: '' }])
  const [selectedId, setSelectedId] = useState('b-1')
  const [zoom, setZoom] = useState(100)
  const stateRef = useRef({ entries, blocks })
  stateRef.current = { entries, blocks }

  const editor = usePluginEditor((loaded) => {
    const parsed = readDocx(loaded.bytes)
    setEntries(parsed.entries)
    setBlocks(parsed.blocks)
    setSelectedId(parsed.blocks[0]?.id ?? 'b-1')
  })

  useEffect(() => {
    editor.registerSaveHandler(() => {
      const bytes = writeDocx(stateRef.current)
      editor.saveBytes(bytes)
    })
  }, [editor])

  const selected = useMemo(() => blocks.find((b) => b.id === selectedId) ?? blocks[0], [blocks, selectedId])
  const canEdit = editor.file?.canEdit ?? false

  const patchSelected = (patch: Partial<DocBlock>) => {
    if (!canEdit || !selected) return
    setBlocks((prev) => prev.map((b) => (b.id === selected.id ? { ...b, ...patch } : b)))
    editor.setDirty(true)
  }

  const addBlock = (afterId: string, style: DocBlock['style'] = 'Normal') => {
    if (!canEdit) return
    const id = `b-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`
    setBlocks((prev) => {
      const idx = prev.findIndex((b) => b.id === afterId)
      const next = [...prev]
      next.splice(idx >= 0 ? idx + 1 : prev.length, 0, { id, style, text: '', align: 'left' })
      return next
    })
    setSelectedId(id)
    editor.setDirty(true)
  }

  const removeBlock = (id: string) => {
    if (!canEdit || blocks.length <= 1) return
    setBlocks((prev) => prev.filter((b) => b.id !== id))
    editor.setDirty(true)
  }

  const wordCount = useMemo(
    () =>
      blocks.reduce((sum, b) => sum + (b.text.trim() ? b.text.trim().split(/\s+/).length : 0), 0),
    [blocks],
  )

  return (
    <div className="ac-app ac-col">
      <Toolbar>
        <Select
          disabled={!canEdit || !selected}
          value={selected?.style ?? 'Normal'}
          onChange={(e) => patchSelected({ style: e.target.value as DocBlock['style'] })}
          style={{ width: 132, height: 30, padding: '2px 8px' }}
        >
          <option value="Normal">Normal text</option>
          <option value="Heading1">Heading 1</option>
          <option value="Heading2">Heading 2</option>
          <option value="Heading3">Heading 3</option>
        </Select>
        <ToolbarDivider />
        <Button variant="text" iconOnly disabled={!canEdit} active={Boolean(selected?.bold)} onClick={() => patchSelected({ bold: !selected?.bold })}>
          <Bold size={15} />
        </Button>
        <Button variant="text" iconOnly disabled={!canEdit} active={Boolean(selected?.italic)} onClick={() => patchSelected({ italic: !selected?.italic })}>
          <Italic size={15} />
        </Button>
        <Button variant="text" iconOnly disabled={!canEdit} active={Boolean(selected?.underline)} onClick={() => patchSelected({ underline: !selected?.underline })}>
          <Underline size={15} />
        </Button>
        <ToolbarDivider />
        <Button variant="text" iconOnly disabled={!canEdit} active={selected?.align !== 'center' && selected?.align !== 'right'} onClick={() => patchSelected({ align: 'left' })}>
          <AlignLeft size={15} />
        </Button>
        <Button variant="text" iconOnly disabled={!canEdit} active={selected?.align === 'center'} onClick={() => patchSelected({ align: 'center' })}>
          <AlignCenter size={15} />
        </Button>
        <Button variant="text" iconOnly disabled={!canEdit} active={selected?.align === 'right'} onClick={() => patchSelected({ align: 'right' })}>
          <AlignRight size={15} />
        </Button>
        <ToolbarDivider />
        <Button variant="tonal" compact disabled={!canEdit} onClick={() => addBlock(selected?.id ?? '')}>
          <Plus size={14} />
          Paragraph
        </Button>
        <div style={{ flex: 1 }} />
        <Chip>{wordCount} words</Chip>
        <Button variant="text" iconOnly onClick={() => setZoom((z) => Math.max(80, z - 10))}>
          <ZoomOut size={14} />
        </Button>
        <Chip>{zoom}%</Chip>
        <Button variant="text" iconOnly onClick={() => setZoom((z) => Math.min(150, z + 10))}>
          <ZoomIn size={14} />
        </Button>
      </Toolbar>

      <div className="ac-scroll" style={{ background: 'var(--color-muted)', padding: '28px 20px' }}>
        <div
          style={{
            width: `${Math.round((816 * zoom) / 100)}px`,
            maxWidth: '100%',
            minHeight: 960,
            margin: '0 auto',
            background: 'var(--color-background)',
            border: '1px solid var(--color-border)',
            borderRadius: 4,
            boxShadow: '0 2px 10px rgba(0,0,0,0.06)',
            padding: '56px 64px',
          }}
        >
          {blocks.map((block) => {
            const st = BLOCK_STYLES[block.style]
            const isSel = block.id === selected?.id
            return (
              <div
                key={block.id}
                className="ac-row"
                style={{
                  alignItems: 'flex-start',
                  gap: 6,
                  margin: st.margin,
                  borderRadius: 6,
                  outline: isSel ? '1px solid color-mix(in srgb, var(--color-primary) 35%, transparent)' : 'none',
                  padding: '2px 6px',
                }}
                onClick={() => setSelectedId(block.id)}
              >
                <textarea
                  rows={Math.max(1, Math.ceil((block.text.length + 1) / 72))}
                  value={block.text}
                  readOnly={!canEdit}
                  placeholder={block.style === 'Normal' ? 'Type something...' : block.style}
                  onFocus={() => setSelectedId(block.id)}
                  onChange={(e) => {
                    const text = e.target.value
                    setBlocks((prev) => prev.map((b) => (b.id === block.id ? { ...b, text } : b)))
                    editor.setDirty(true)
                  }}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' && !e.shiftKey) {
                      e.preventDefault()
                      addBlock(block.id)
                    }
                  }}
                  style={{
                    flex: 1,
                    border: 0,
                    outline: 'none',
                    resize: 'none',
                    background: 'transparent',
                    color: 'var(--color-foreground)',
                    fontFamily: 'inherit',
                    fontSize: st.fontSize,
                    fontWeight: block.bold ? 700 : st.fontWeight,
                    fontStyle: block.italic ? 'italic' : 'normal',
                    textDecoration: block.underline ? 'underline' : 'none',
                    textAlign: block.align ?? 'left',
                    lineHeight: 1.55,
                  }}
                />
                {canEdit && isSel && blocks.length > 1 ? (
                  <Button variant="text" iconOnly onClick={() => removeBlock(block.id)} title="Delete block">
                    <Trash2 size={13} />
                  </Button>
                ) : null}
              </div>
            )
          })}
        </div>
      </div>
    </div>
  )
}
