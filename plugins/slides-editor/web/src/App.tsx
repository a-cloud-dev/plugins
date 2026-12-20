import { RowButton } from '@acloud/plugin-sdk'
import { Textarea } from '@acloud/plugin-sdk'
import { Input } from '@acloud/plugin-sdk'
import { useEffect, useRef, useState } from 'react'
import { ChevronLeft, ChevronRight, Copy, Play, Plus, Trash2, X } from 'lucide-react'
import {
  Button,
  Chip,
  Select,
  Toolbar,
  ToolbarDivider,
  usePluginEditor,
  type ZipEntries,
} from '@acloud/plugin-sdk'
import { readPptx, writePptx, type SlideModel } from './pptx'

type ThemeKey = 'blue' | 'slate' | 'emerald' | 'amber'

const THEMES: Record<ThemeKey, { bg: string; fg: string; accent: string }> = {
  blue: { bg: '#ffffff', fg: '#1f1f1f', accent: '#1a73e8' },
  slate: { bg: '#13161f', fg: '#f1f5f9', accent: '#60a5fa' },
  emerald: { bg: '#f6fbf7', fg: '#102a1d', accent: '#188038' },
  amber: { bg: '#fffbf2', fg: '#2b1e08', accent: '#e37400' },
}

export function App() {
  const [entries, setEntries] = useState<ZipEntries>({})
  const [slides, setSlides] = useState<SlideModel[]>([
    { id: 's-1', title: 'Presentation Title', body: 'Click to add talking points...' },
  ])
  const [activeIdx, setActiveIdx] = useState(0)
  const [themeKey, setThemeKey] = useState<ThemeKey>('blue')
  const [presenting, setPresenting] = useState(false)
  const stateRef = useRef({ entries, slides })
  stateRef.current = { entries, slides }

  const editor = usePluginEditor((loaded) => {
    const parsed = readPptx(loaded.bytes)
    setEntries(parsed.entries)
    setSlides(parsed.slides)
    setActiveIdx(0)
  })

  useEffect(() => {
    editor.registerSaveHandler(() => {
      editor.saveBytes(writePptx(stateRef.current))
    })
  }, [editor])

  useEffect(() => {
    if (!presenting) return
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setPresenting(false)
      else if (e.key === 'ArrowRight' || e.key === ' ') setActiveIdx((i) => Math.min(slides.length - 1, i + 1))
      else if (e.key === 'ArrowLeft') setActiveIdx((i) => Math.max(0, i - 1))
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [presenting, slides.length])

  const active = slides[activeIdx] ?? slides[0]
  const canEdit = editor.file?.canEdit ?? false
  const theme = THEMES[themeKey]

  const patchSlide = (patch: Partial<SlideModel>) => {
    if (!canEdit) return
    setSlides((prev) => prev.map((s, idx) => (idx === activeIdx ? { ...s, ...patch } : s)))
    editor.setDirty(true)
  }

  const addSlide = () => {
    if (!canEdit) return
    const next: SlideModel = { id: `s-${Date.now()}`, title: `Slide ${slides.length + 1}`, body: '' }
    setSlides((prev) => [...prev, next])
    setActiveIdx(slides.length)
    editor.setDirty(true)
  }

  const duplicateSlide = () => {
    if (!canEdit || !active) return
    const copy: SlideModel = { ...active, id: `s-${Date.now()}` }
    setSlides((prev) => {
      const next = [...prev]
      next.splice(activeIdx + 1, 0, copy)
      return next
    })
    setActiveIdx(activeIdx + 1)
    editor.setDirty(true)
  }

  const removeSlide = () => {
    if (!canEdit || slides.length <= 1) return
    setSlides((prev) => prev.filter((_, idx) => idx !== activeIdx))
    setActiveIdx((i) => Math.max(0, i - 1))
    editor.setDirty(true)
  }

  if (presenting && active) {
    return (
      <div
        className="ac-app ac-col"
        style={{ background: theme.bg, color: theme.fg, padding: 56, justifyContent: 'space-between' }}
      >
        <div className="ac-row" style={{ justifyContent: 'space-between' }}>
          <span style={{ width: 64, height: 6, borderRadius: 99, background: theme.accent, display: 'inline-block' }} />
          <Button variant="outlined" compact onClick={() => setPresenting(false)}>
            <X size={14} />
            Exit
          </Button>
        </div>
        <div style={{ maxWidth: 960, margin: '0 auto', width: '100%' }}>
          <h1 style={{ fontSize: 52, fontWeight: 700, margin: '0 0 24px', lineHeight: 1.15 }}>{active.title}</h1>
          <div style={{ fontSize: 26, lineHeight: 1.55, whiteSpace: 'pre-wrap', opacity: 0.9 }}>{active.body}</div>
        </div>
        <div className="ac-row" style={{ justifyContent: 'space-between' }}>
          <Chip>
            Slide {activeIdx + 1} / {slides.length}
          </Chip>
          <div className="ac-row" style={{ gap: 8 }}>
            <Button variant="outlined" iconOnly disabled={activeIdx === 0} onClick={() => setActiveIdx((i) => Math.max(0, i - 1))}>
              <ChevronLeft size={16} />
            </Button>
            <Button
              variant="outlined"
              iconOnly
              disabled={activeIdx >= slides.length - 1}
              onClick={() => setActiveIdx((i) => Math.min(slides.length - 1, i + 1))}
            >
              <ChevronRight size={16} />
            </Button>
          </div>
        </div>
      </div>
    )
  }

  return (
    <div className="ac-app ac-col">
      <Toolbar>
        <Button variant="tonal" compact disabled={!canEdit} onClick={addSlide}>
          <Plus size={14} />
          New slide
        </Button>
        <Button variant="text" compact disabled={!canEdit} onClick={duplicateSlide}>
          <Copy size={14} />
          Duplicate
        </Button>
        <Button variant="text" compact disabled={!canEdit || slides.length <= 1} onClick={removeSlide}>
          <Trash2 size={14} />
          Delete
        </Button>
        <ToolbarDivider />
        <Select
          value={themeKey}
          onChange={(e) => setThemeKey(e.target.value as ThemeKey)}
          style={{ width: 140, height: 30, padding: '2px 8px' }}
        >
          <option value="blue">Workspace Blue</option>
          <option value="slate">Midnight Slate</option>
          <option value="emerald">Forest Emerald</option>
          <option value="amber">Warm Amber</option>
        </Select>
        <div style={{ flex: 1 }} />
        <Chip>
          {activeIdx + 1} / {slides.length}
        </Chip>
        <Button variant="filled" compact onClick={() => setPresenting(true)}>
          <Play size={14} />
          Present
        </Button>
      </Toolbar>

      <div className="ac-row" style={{ flex: 1, minHeight: 0, alignItems: 'stretch' }}>
        <aside className="ac-sidebar" style={{ width: 224, padding: 10, gap: 8 }}>
          <div className="ac-scroll ac-col" style={{ gap: 8 }}>
            {slides.map((s, idx) => (
              <RowButton
                key={s.id}
                type="button"
                onClick={() => setActiveIdx(idx)}
                style={{
                  textAlign: 'left',
                  padding: 10,
                  borderRadius: 8,
                  cursor: 'pointer',
                  background: theme.bg,
                  color: theme.fg,
                  border: idx === activeIdx ? `2px solid ${theme.accent}` : '1px solid var(--color-border)',
                  aspectRatio: '16 / 9',
                  display: 'flex',
                  flexDirection: 'column',
                  justifyContent: 'space-between',
                }}
              >
                <span style={{ fontSize: 10, opacity: 0.65 }}>{idx + 1}</span>
                <div style={{ fontWeight: 600, fontSize: 12, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                  {s.title || 'Untitled slide'}
                </div>
                <div style={{ fontSize: 10, opacity: 0.7, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                  {s.body || '—'}
                </div>
              </RowButton>
            ))}
          </div>
        </aside>

        <div
          className="ac-scroll"
          style={{
            flex: 1,
            background: 'var(--color-muted)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            padding: 32,
          }}
        >
          <div
            className="ac-col"
            style={{
              width: '100%',
              maxWidth: 920,
              aspectRatio: '16 / 9',
              background: theme.bg,
              color: theme.fg,
              borderRadius: 10,
              border: '1px solid var(--color-border)',
              boxShadow: '0 8px 28px rgba(0,0,0,0.10)',
              padding: '44px 56px',
              gap: 18,
            }}
          >
            <div style={{ width: 56, height: 5, borderRadius: 99, background: theme.accent }} />
            <Input
              value={active.title}
              readOnly={!canEdit}
              placeholder="Slide title"
              onChange={(e) => patchSlide({ title: e.target.value })}
              style={{
                border: 0,
                outline: 'none',
                background: 'transparent',
                color: theme.fg,
                fontSize: 36,
                fontWeight: 700,
              }}
            />
            <Textarea
              value={active.body}
              readOnly={!canEdit}
              placeholder="Add bullet points or speaker content..."
              onChange={(e) => patchSlide({ body: e.target.value })}
              style={{
                flex: 1,
                border: 0,
                outline: 'none',
                resize: 'none',
                background: 'transparent',
                color: theme.fg,
                fontSize: 20,
                lineHeight: 1.55,
                fontFamily: 'inherit',
                opacity: 0.9,
              }}
            />
          </div>
        </div>
      </div>
    </div>
  )
}
