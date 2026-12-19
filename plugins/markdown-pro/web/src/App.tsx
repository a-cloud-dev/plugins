import { RowButton, Textarea } from '@acloud/plugin-sdk'
import './style.css'
import { useEffect, useMemo, useRef, useState } from 'react'
import {
  Bold,
  CheckSquare,
  Code,
  Columns2,
  Eye,
  Heading1,
  Heading2,
  Italic,
  Link2,
  List,
  ListTree,
  Pencil,
  Quote,
  Table,
} from 'lucide-react'
import { Button, Chip, Toolbar, ToolbarDivider, usePluginEditor } from '@acloud/plugin-sdk'
import { extractOutline, MarkdownView } from './markdown'

type ViewMode = 'write' | 'split' | 'preview'

export function App() {
  const [content, setContent] = useState('')
  const [viewMode, setViewMode] = useState<ViewMode>(() => window.innerWidth < 680 ? 'write' : 'split')
  const [showOutline, setShowOutline] = useState(() => window.innerWidth >= 1000)
  const textRef = useRef<HTMLTextAreaElement>(null)
  const contentRef = useRef(content)
  contentRef.current = content

  const editor = usePluginEditor((loaded) => {
    setContent(loaded.text)
    void editor
      .call<{ prefs?: { viewMode?: ViewMode; showOutline?: boolean } }>('prefs.get')
      .then((res) => {
        if (res?.prefs?.viewMode) setViewMode(res.prefs.viewMode)
        if (typeof res?.prefs?.showOutline === 'boolean') setShowOutline(res.prefs.showOutline)
      })
      .catch(() => undefined)
  })

  useEffect(() => {
    editor.registerSaveHandler(() => {
      editor.saveText(contentRef.current)
    })
  }, [editor])

  const updateContent = (next: string) => {
    setContent(next)
    editor.setDirty(true)
  }

  const persistPrefs = (nextMode: ViewMode, nextOutline: boolean) => {
    setViewMode(nextMode)
    setShowOutline(nextOutline)
    void editor.call('prefs.set', { viewMode: nextMode, showOutline: nextOutline }).catch(() => undefined)
  }

  const wrapSelection = (before: string, after = '') => {
    const el = textRef.current
    if (!el || !editor.file?.canEdit) return
    const start = el.selectionStart
    const end = el.selectionEnd
    const selected = content.slice(start, end)
    const next = content.slice(0, start) + before + selected + after + content.slice(end)
    updateContent(next)
    window.requestAnimationFrame(() => {
      el.focus()
      el.setSelectionRange(start + before.length, end + before.length)
    })
  }

  const toggleTask = (lineIndex: number) => {
    if (!editor.file?.canEdit) return
    const lines = content.split('\n')
    const line = lines[lineIndex]
    if (!line) return
    lines[lineIndex] = line.includes('[ ]') ? line.replace('[ ]', '[x]') : line.replace(/\[[xX]\]/, '[ ]')
    updateContent(lines.join('\n'))
  }

  const outline = useMemo(() => extractOutline(content), [content])
  const wordCount = useMemo(() => (content.trim() ? content.trim().split(/\s+/).length : 0), [content])
  const readMins = Math.max(1, Math.ceil(wordCount / 200))
  const canEdit = editor.file?.canEdit ?? false

  return (
    <div className="ac-app ac-col markdown-editor">
      <Toolbar>
        <Button variant="text" iconOnly active={viewMode === 'write'} title="Write" onClick={() => persistPrefs('write', showOutline)}>
          <Pencil size={15} />
        </Button>
        <Button variant="text" iconOnly active={viewMode === 'split'} title="Split view" onClick={() => persistPrefs('split', showOutline)}>
          <Columns2 size={15} />
        </Button>
        <Button variant="text" iconOnly active={viewMode === 'preview'} title="Preview" onClick={() => persistPrefs('preview', showOutline)}>
          <Eye size={15} />
        </Button>
        <ToolbarDivider />
        <Button variant="text" iconOnly disabled={!canEdit} title="Heading 1" onClick={() => wrapSelection('# ')}>
          <Heading1 size={15} />
        </Button>
        <Button variant="text" iconOnly disabled={!canEdit} title="Heading 2" onClick={() => wrapSelection('## ')}>
          <Heading2 size={15} />
        </Button>
        <Button variant="text" iconOnly disabled={!canEdit} title="Bold" onClick={() => wrapSelection('**', '**')}>
          <Bold size={15} />
        </Button>
        <Button variant="text" iconOnly disabled={!canEdit} title="Italic" onClick={() => wrapSelection('*', '*')}>
          <Italic size={15} />
        </Button>
        <Button variant="text" iconOnly disabled={!canEdit} title="Code" onClick={() => wrapSelection('`', '`')}>
          <Code size={15} />
        </Button>
        <Button variant="text" iconOnly disabled={!canEdit} title="Quote" onClick={() => wrapSelection('> ')}>
          <Quote size={15} />
        </Button>
        <Button variant="text" iconOnly disabled={!canEdit} title="Bullet list" onClick={() => wrapSelection('- ')}>
          <List size={15} />
        </Button>
        <Button variant="text" iconOnly disabled={!canEdit} title="Task list" onClick={() => wrapSelection('- [ ] ')}>
          <CheckSquare size={15} />
        </Button>
        <Button
          variant="text"
          iconOnly
          disabled={!canEdit}
          title="Table"
          onClick={() => wrapSelection('\n| Column A | Column B |\n| --- | --- |\n| Value 1 | Value 2 |\n')}
        >
          <Table size={15} />
        </Button>
        <Button variant="text" iconOnly disabled={!canEdit} title="Link" onClick={() => wrapSelection('[', '](https://)')}>
          <Link2 size={15} />
        </Button>
        <div style={{ flex: 1 }} />

        <Button
          variant="text"
          compact
          active={showOutline}
          onClick={() => persistPrefs(viewMode, !showOutline)}
        >
          <ListTree size={14} />
          Outline
        </Button>
      </Toolbar>

      <div className="ac-row" style={{ flex: 1, minHeight: 0, alignItems: 'stretch' }}>
        {showOutline ? (
          <aside className="ac-sidebar" style={{ width: 220, padding: 12 }}>
            <div className="ac-muted" style={{ fontSize: 11, fontWeight: 600, textTransform: 'uppercase', marginBottom: 8 }}>
              Outline
            </div>
            <div className="ac-scroll ac-col" style={{ gap: 2 }}>
              {outline.length === 0 ? (
                <span className="ac-muted" style={{ fontSize: 12 }}>
                  Add # headings to build an outline.
                </span>
              ) : (
                outline.map((h) => (
                  <RowButton
                    key={`${h.line}-${h.text}`}
                    type="button"
                    className="ac-nav-item"
                    style={{ paddingLeft: 8 + (h.level - 1) * 12, fontSize: 12 }}
                    onClick={() => {
                      if (!textRef.current) {
                        document.getElementById('heading-' + h.line)?.scrollIntoView()
                        return
                      }
                      const el = textRef.current
                      const offset = content.split('\n').slice(0, h.line).reduce((sum, line) => sum + line.length + 1, 0)
                      el.focus()
                      el.setSelectionRange(offset, offset)
                      el.scrollTop = Math.max(0, h.line * 23 - 36)
                    }}
                  >
                    <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{h.text}</span>
                  </RowButton>
                ))
              )}
            </div>
          </aside>
        ) : null}

        {viewMode !== 'preview' ? (
          <Textarea aria-label="Markdown source"
            ref={textRef}
            value={content}
            readOnly={!canEdit}
            spellCheck
            placeholder="Write Markdown..."
            onChange={(e) => updateContent(e.target.value)}
            onKeyDown={(e) => {
              if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'b') {
                e.preventDefault()
                wrapSelection('**', '**')
              } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'i') {
                e.preventDefault()
                wrapSelection('*', '*')
              }
            }}
            style={{
              flex: 1,
              height: '100%',
              border: 0,
              borderRight: viewMode === 'split' ? '1px solid var(--color-border)' : 'none',
              padding: '24px 28px',
              resize: 'none',
              outline: 'none',
              background: 'var(--color-background)',
              color: 'var(--color-foreground)',
              fontFamily: 'ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace',
              fontSize: 14,
              lineHeight: 1.65,
            }}
          />
        ) : null}

        {viewMode !== 'write' ? (
          <div className="ac-scroll md-preview" style={{ flex: 1, padding: '24px 36px' }}>
            <div style={{ maxWidth: 760, margin: '0 auto' }}>
              <MarkdownView source={content} onToggleTask={canEdit ? toggleTask : undefined} />
            </div>
          </div>
        ) : null}
      </div>
      <footer className="md-status"><span>Markdown</span><span>{wordCount} words</span><span>{readMins} min read</span></footer>
    </div>
  )
}
