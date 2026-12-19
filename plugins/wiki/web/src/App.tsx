import { useCallback, useEffect, useMemo, useState } from 'react'
import {
  BookOpen,
  Columns2,
  Download,
  Eye,
  FilePlus2,
  FileText,
  FolderPlus,
  History,
  LayoutTemplate,
  MessageSquare,
  Paperclip,
  Pencil,
  Plus,
  RotateCcw,
  Save,
  Search,
  Star,
  Trash2,
} from 'lucide-react'
import {
  Button,
  Chip,
  EmptyState,
  Input,
  Modal,
  Toolbar,
  ToolbarDivider,
  usePlugin,
} from '@acloud/plugin-sdk'
import { MarkdownView } from '../../../markdown-pro/web/src/markdown'

type SpaceRow = { id: number; data: { name: string; key: string; description?: string } }
type PageRow = {
  id: number
  updatedAt: number
  data: {
    spaceId: number
    parentId: number | null
    title: string
    body: string
    starred?: boolean
    trashed?: boolean
    labels?: string[]
    reactions?: Record<string, number>
  }
}
type CommentRow = { id: number; createdAt: number; data: { pageId: number; author: string; body: string } }
type TemplateRow = { id: number; data: { name: string; body: string } }
type RevisionRow = { id: number; createdAt: number; data: { pageId: number; title: string; body: string } }
type DriveFile = { id: number; name: string; isDir: boolean }

const EMOJIS = ['👍', '🚀', '❤️', '👀'] as const

export function App() {
  const { call, toast, navigate } = usePlugin()
  const [spaces, setSpaces] = useState<SpaceRow[]>([])
  const [pages, setPages] = useState<PageRow[]>([])
  const [comments, setComments] = useState<CommentRow[]>([])
  const [templates, setTemplates] = useState<TemplateRow[]>([])
  const [driveFiles, setDriveFiles] = useState<DriveFile[]>([])
  const [activeSpaceId, setActiveSpaceId] = useState<number | null>(null)
  const [activePageId, setActivePageId] = useState<number | null>(null)
  const [search, setSearch] = useState('')
  const [filter, setFilter] = useState<'all' | 'starred' | 'trash'>('all')
  const [mode, setMode] = useState<'read' | 'split' | 'edit'>('read')
  const [draftTitle, setDraftTitle] = useState('')
  const [draftBody, setDraftBody] = useState('')
  const [draftLabels, setDraftLabels] = useState('')
  const [dirty, setDirty] = useState(false)
  const [saving, setSaving] = useState(false)
  const [showNewSpace, setShowNewSpace] = useState(false)
  const [spaceName, setSpaceName] = useState('')
  const [spaceKey, setSpaceKey] = useState('')
  const [showTemplates, setShowTemplates] = useState(false)
  const [showComments, setShowComments] = useState(false)
  const [commentText, setCommentText] = useState('')
  const [revisions, setRevisions] = useState<RevisionRow[] | null>(null)
  const [showLinkDrive, setShowLinkDrive] = useState(false)

  const load = useCallback(async () => {
    const res = await call<{
      spaces: SpaceRow[]
      pages: PageRow[]
      comments: CommentRow[]
      templates: TemplateRow[]
      files: DriveFile[]
    }>('bootstrap')
    setSpaces(res.spaces ?? [])
    setPages(res.pages ?? [])
    setComments(res.comments ?? [])
    setTemplates(res.templates ?? [])
    setDriveFiles((res.files ?? []).filter((f) => !f.isDir))
    setActiveSpaceId((prev) => prev ?? res.spaces?.[0]?.id ?? null)
    setActivePageId((prev) => prev ?? (res.pages ?? []).find((p) => !p.data.trashed)?.id ?? null)
  }, [call])

  useEffect(() => {
    void load().catch((e: Error) => toast(e.message))
  }, [load, toast])

  const activePage = useMemo(() => pages.find((p) => p.id === activePageId) ?? null, [pages, activePageId])
  const pageComments = useMemo(
    () => comments.filter((c) => c.data.pageId === activePageId),
    [comments, activePageId],
  )

  useEffect(() => {
    if (activePage) {
      setDraftTitle(activePage.data.title)
      setDraftBody(activePage.data.body)
      setDraftLabels((activePage.data.labels ?? []).join(', '))
      setDirty(false)
    }
  }, [activePage])

  const visiblePages = useMemo(() => {
    const q = search.trim().toLowerCase()
    return pages.filter((p) => {
      if (activeSpaceId && p.data.spaceId !== activeSpaceId) return false
      if (filter === 'trash') return Boolean(p.data.trashed)
      if (p.data.trashed) return false
      if (filter === 'starred' && !p.data.starred) return false
      if (!q) return true
      return (
        p.data.title.toLowerCase().includes(q) ||
        p.data.body.toLowerCase().includes(q) ||
        (p.data.labels ?? []).some((l) => l.toLowerCase().includes(q))
      )
    })
  }, [pages, activeSpaceId, filter, search])

  const orderedTree = useMemo(() => {
    const byParent = new Map<number | null, PageRow[]>()
    for (const p of visiblePages) {
      const parent = visiblePages.some((x) => x.id === p.data.parentId) ? p.data.parentId : null
      const list = byParent.get(parent) ?? []
      list.push(p)
      byParent.set(parent, list)
    }
    const out: Array<{ page: PageRow; depth: number }> = []
    const walk = (parentId: number | null, depth: number) => {
      for (const p of byParent.get(parentId) ?? []) {
        out.push({ page: p, depth })
        walk(p.id, depth + 1)
      }
    }
    walk(null, 0)
    return out
  }, [visiblePages])

  const createSpace = async () => {
    if (!spaceName.trim()) return
    const res = await call<{ item?: SpaceRow }>('space.create', {
      name: spaceName.trim(),
      key: (spaceKey.trim() || spaceName.trim().slice(0, 4)).toUpperCase(),
    })
    setShowNewSpace(false)
    setSpaceName('')
    setSpaceKey('')
    await load()
    if (res.item) setActiveSpaceId(res.item.id)
    toast('Space created')
  }

  const createPage = async (parentId: number | null = null, title = 'Untitled page', body = '# Untitled page\n\n') => {
    if (!activeSpaceId) return
    const res = await call<{ item?: PageRow }>('page.create', { spaceId: activeSpaceId, parentId, title, body })
    setFilter('all')
    await load()
    if (res.item) {
      setActivePageId(res.item.id)
      setMode('split')
    }
    toast(parentId ? 'Sub-page created' : 'Page created')
  }

  const savePage = async () => {
    if (!activePage || saving) return
    setSaving(true)
    try {
      const labels = draftLabels
        .split(',')
        .map((s) => s.trim())
        .filter(Boolean)
      await call('page.update', { id: activePage.id, title: draftTitle, body: draftBody, labels })
      await load()
      setDirty(false)
      toast('Page saved')
    } finally {
      setSaving(false)
    }
  }

  const react = async (emoji: string) => {
    if (!activePage) return
    const next = { ...(activePage.data.reactions ?? {}) }
    next[emoji] = (next[emoji] ?? 0) + 1
    await call('page.update', { id: activePage.id, reactions: next })
    await load()
  }

  const addComment = async () => {
    if (!activePage || !commentText.trim()) return
    await call('comment.create', { pageId: activePage.id, body: commentText.trim() })
    setCommentText('')
    await load()
  }

  const exportMarkdown = () => {
    if (!activePage) return
    const blob = new Blob([`# ${draftTitle}\n\n${draftBody}`], { type: 'text/markdown;charset=utf-8' })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = `${draftTitle.toLowerCase().replace(/[^a-z0-9]+/g, '-') || 'page'}.md`
    a.click()
    URL.revokeObjectURL(url)
  }

  return (
    <div className="ac-app">
      <aside className="ac-sidebar">
        <div className="ac-row" style={{ padding: '12px 12px 8px', justifyContent: 'space-between' }}>
          <div className="ac-row" style={{ gap: 8, fontWeight: 600 }}>
            <BookOpen size={17} color="var(--color-primary)" />
            <span>Wiki</span>
          </div>
          <Button variant="tonal" compact onClick={() => setShowNewSpace(true)}>
            <FolderPlus size={14} />
            Space
          </Button>
        </div>

        <div style={{ padding: '0 10px 8px' }}>
          <div style={{ position: 'relative' }}>
            <Search size={14} style={{ position: 'absolute', left: 9, top: 9, opacity: 0.55 }} />
            <Input placeholder="Search pages or labels..." value={search} onChange={(e) => setSearch(e.target.value)} style={{ paddingLeft: 28 }} />
          </div>
        </div>

        <div style={{ padding: '0 8px 8px', display: 'flex', gap: 4, flexWrap: 'wrap' }}>
          {spaces.map((space) => (
            <Button key={space.id} variant={activeSpaceId === space.id ? 'tonal' : 'text'} compact onClick={() => setActiveSpaceId(space.id)}>
              {space.data.name}
            </Button>
          ))}
        </div>

        <div className="ac-row" style={{ padding: '4px 10px', gap: 4 }}>
          <Button variant="text" compact active={filter === 'all'} onClick={() => setFilter('all')}>All</Button>
          <Button variant="text" compact active={filter === 'starred'} onClick={() => setFilter('starred')}>
            <Star size={12} /> Starred
          </Button>
          <Button variant="text" compact active={filter === 'trash'} onClick={() => setFilter('trash')}>
            <Trash2 size={12} /> Trash
          </Button>
        </div>

        <div className="ac-row" style={{ padding: '4px 10px 6px', gap: 6 }}>
          <Button variant="filled" compact style={{ flex: 1 }} onClick={() => void createPage(null)}>
            <Plus size={14} /> New page
          </Button>
          <Button variant="outlined" compact onClick={() => setShowTemplates(true)} title="From template">
            <LayoutTemplate size={14} />
          </Button>
        </div>

        <div className="ac-scroll ac-col" style={{ padding: 8, gap: 2 }}>
          {orderedTree.map(({ page, depth }) => (
            <div key={page.id} className="ac-row" style={{ gap: 2 }}>
              <button
                type="button"
                className={`ac-nav-item ${activePageId === page.id ? 'ac-nav-item-active' : ''}`}
                style={{ paddingLeft: 10 + depth * 14, flex: 1 }}
                onClick={() => setActivePageId(page.id)}
              >
                <FileText size={14} style={{ flexShrink: 0 }} />
                <span style={{ flex: 1, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{page.data.title}</span>
                {page.data.starred ? <Star size={11} fill="currentColor" /> : null}
              </button>
              {!page.data.trashed ? (
                <Button variant="text" iconOnly title="Add sub-page" onClick={() => void createPage(page.id, 'Sub-page', '# Sub-page\n\n')}>
                  <FilePlus2 size={13} />
                </Button>
              ) : null}
            </div>
          ))}
        </div>
      </aside>

      <main className="ac-col" style={{ flex: 1 }}>
        {activePage ? (
          <>
            <Toolbar>
              <Button variant="text" compact active={mode === 'read'} onClick={() => setMode('read')}><Eye size={14} /> Read</Button>
              <Button variant="text" compact active={mode === 'split'} onClick={() => setMode('split')}><Columns2 size={14} /> Split</Button>
              <Button variant="text" compact active={mode === 'edit'} onClick={() => setMode('edit')}><Pencil size={14} /> Edit</Button>
              <ToolbarDivider />
              <Button
                variant="text"
                iconOnly
                active={Boolean(activePage.data.starred)}
                onClick={() => void call('page.update', { id: activePage.id, starred: !activePage.data.starred }).then(load)}
              >
                <Star size={15} fill={activePage.data.starred ? 'currentColor' : 'none'} />
              </Button>
              <Button variant="text" compact onClick={() => setShowComments((v) => !v)}>
                <MessageSquare size={14} /> {pageComments.length}
              </Button>
              <Button
                variant="text"
                compact
                onClick={() => void call<{ revisions: RevisionRow[] }>('page.revisions', { pageId: activePage.id }).then((r) => setRevisions(r.revisions ?? []))}
              >
                <History size={14} /> History
              </Button>
              <Button variant="text" compact onClick={() => setShowLinkDrive(true)}><Paperclip size={14} /> Drive</Button>
              <Button variant="text" iconOnly onClick={exportMarkdown} title="Export Markdown"><Download size={15} /></Button>
              <div style={{ flex: 1 }} />
              {activePage.data.trashed ? (
                <>
                  <Button
                    variant="tonal"
                    compact
                    onClick={() => void call('page.update', { id: activePage.id, trashed: false }).then(() => { setFilter('all'); return load() })}
                  >
                    <RotateCcw size={14} /> Restore
                  </Button>
                  <Button variant="outlined" compact onClick={() => void call('page.delete', { id: activePage.id }).then(() => { setActivePageId(null); return load() })}>
                    Delete forever
                  </Button>
                </>
              ) : (
                <>
                  {dirty ? <Chip tone="warning">Unsaved</Chip> : <Chip tone="success">Saved</Chip>}
                  <Button variant="filled" compact disabled={!dirty || saving} onClick={() => void savePage()}>
                    <Save size={14} /> Save
                  </Button>
                  <Button
                    variant="text"
                    iconOnly
                    title="Move to trash"
                    onClick={() => void call('page.update', { id: activePage.id, trashed: true }).then(() => { toast('Moved to trash'); return load() })}
                  >
                    <Trash2 size={15} />
                  </Button>
                </>
              )}
            </Toolbar>

            <div className="ac-row" style={{ flex: 1, minHeight: 0, alignItems: 'stretch' }}>
              {mode !== 'read' ? (
                <div className="ac-col" style={{ flex: 1, borderRight: mode === 'split' ? '1px solid var(--color-border)' : 'none', padding: 20, gap: 10 }}>
                  <Input
                    value={draftTitle}
                    onChange={(e) => { setDraftTitle(e.target.value); setDirty(true) }}
                    style={{ fontSize: 20, fontWeight: 600, border: 0, padding: '4px 0', borderBottom: '1px solid var(--color-border)', borderRadius: 0 }}
                  />
                  <Input
                    placeholder="Labels (comma-separated)..."
                    value={draftLabels}
                    onChange={(e) => { setDraftLabels(e.target.value); setDirty(true) }}
                    style={{ fontSize: 12 }}
                  />
                  <textarea
                    value={draftBody}
                    onChange={(e) => { setDraftBody(e.target.value); setDirty(true) }}
                    style={{
                      flex: 1, border: 0, outline: 'none', resize: 'none', background: 'transparent',
                      color: 'var(--color-foreground)', fontFamily: 'ui-monospace, SFMono-Regular, Menlo, monospace', fontSize: 13.5, lineHeight: 1.65,
                    }}
                  />
                </div>
              ) : null}

              {mode !== 'edit' ? (
                <div className="ac-scroll" style={{ flex: 1, padding: '28px 40px' }}>
                  <div style={{ maxWidth: 780, margin: '0 auto' }}>
                    <h1 style={{ margin: '0 0 10px', fontSize: 30, fontWeight: 700 }}>{draftTitle}</h1>
                    <div className="ac-row" style={{ gap: 6, marginBottom: 18, flexWrap: 'wrap' }}>
                      {(activePage.data.labels ?? []).map((l) => <Chip key={l} tone="primary">{l}</Chip>)}
                      {EMOJIS.map((em) => (
                        <Button key={em} variant="outlined" compact onClick={() => void react(em)}>
                          {em} {activePage.data.reactions?.[em] ?? 0}
                        </Button>
                      ))}
                    </div>
                    <MarkdownView source={draftBody} />
                  </div>
                </div>
              ) : null}

              {showComments ? (
                <aside className="ac-sidebar" style={{ width: 280, borderRight: 0, borderLeft: '1px solid var(--color-border)', padding: 12, gap: 10 }}>
                  <div style={{ fontWeight: 600 }}>Comments ({pageComments.length})</div>
                  <div className="ac-scroll ac-col" style={{ gap: 8 }}>
                    {pageComments.map((c) => (
                      <div key={c.id} className="ac-card" style={{ padding: 10 }}>
                        <div className="ac-row" style={{ justifyContent: 'space-between', marginBottom: 4 }}>
                          <span style={{ fontWeight: 600, fontSize: 12 }}>{c.data.author}</span>
                          <Button variant="text" iconOnly onClick={() => void call('comment.delete', { id: c.id }).then(load)}>
                            <Trash2 size={12} />
                          </Button>
                        </div>
                        <div style={{ fontSize: 13 }}>{c.data.body}</div>
                      </div>
                    ))}
                  </div>
                  <div className="ac-row" style={{ gap: 6 }}>
                    <Input
                      placeholder="Write a comment..."
                      value={commentText}
                      onChange={(e) => setCommentText(e.target.value)}
                      onKeyDown={(e) => { if (e.key === 'Enter') void addComment() }}
                    />
                    <Button variant="filled" compact onClick={() => void addComment()}>Send</Button>
                  </div>
                </aside>
              ) : null}
            </div>
          </>
        ) : (
          <EmptyState
            icon={<BookOpen size={36} />}
            title="Select or create a page"
            description="Organize nested spaces, templates, comments, and Drive files."
            action={<Button variant="filled" onClick={() => void createPage(null)}><Plus size={15} /> Create first page</Button>}
          />
        )}
      </main>

      {showNewSpace ? (
        <Modal title="Create space" onClose={() => setShowNewSpace(false)} actions={<><Button onClick={() => setShowNewSpace(false)}>Cancel</Button><Button variant="filled" onClick={() => void createSpace()}>Create</Button></>}>
          <Input placeholder="Space name" value={spaceName} onChange={(e) => setSpaceName(e.target.value)} />
          <Input placeholder="Key (e.g. ENG)" value={spaceKey} onChange={(e) => setSpaceKey(e.target.value)} />
        </Modal>
      ) : null}

      {showTemplates ? (
        <Modal
          title="Create page from template"
          onClose={() => setShowTemplates(false)}
          actions={
            activePage ? (
              <Button variant="tonal" onClick={() => void call('template.create', { name: draftTitle, body: draftBody }).then(() => { toast('Saved current page as template'); return load() })}>
                Save current page as template
              </Button>
            ) : undefined
          }
        >
          <div className="ac-col" style={{ gap: 8 }}>
            {templates.map((tpl) => (
              <button
                key={tpl.id}
                type="button"
                className="ac-nav-item"
                onClick={() => { setShowTemplates(false); void createPage(null, tpl.data.name, tpl.data.body) }}
              >
                <LayoutTemplate size={14} />
                <span>{tpl.data.name}</span>
              </button>
            ))}
          </div>
        </Modal>
      ) : null}

      {revisions ? (
        <Modal title="Page revisions" onClose={() => setRevisions(null)}>
          <div className="ac-col" style={{ gap: 8, maxHeight: 320, overflow: 'auto' }}>
            {revisions.length === 0 ? <span className="ac-muted">No previous revisions yet.</span> : revisions.map((rev) => (
              <div key={rev.id} className="ac-card ac-row" style={{ justifyContent: 'space-between', padding: 10 }}>
                <div>
                  <div style={{ fontWeight: 600, fontSize: 13 }}>{rev.data.title}</div>
                  <div className="ac-muted" style={{ fontSize: 11 }}>{new Date(rev.createdAt * 1000).toLocaleString()}</div>
                </div>
                <Button variant="tonal" compact onClick={() => { setDraftTitle(rev.data.title); setDraftBody(rev.data.body); setDirty(true); setRevisions(null); toast('Revision loaded — click Save') }}>
                  Restore
                </Button>
              </div>
            ))}
          </div>
        </Modal>
      ) : null}

      {showLinkDrive ? (
        <Modal title="Attach Drive file" onClose={() => setShowLinkDrive(false)}>
          <div className="ac-col" style={{ gap: 6, maxHeight: 320, overflow: 'auto' }}>
            {driveFiles.length === 0 ? (
              <Button variant="tonal" compact onClick={() => navigate('/files')}>Open Drive</Button>
            ) : driveFiles.map((file) => (
              <button
                key={file.id}
                type="button"
                className="ac-nav-item"
                onClick={() => {
                  if (!activePage) return
                  void call('page.link_file', { pageId: activePage.id, fileId: file.id, title: `${activePage.data.title} ↔ ${file.name}` })
                    .then(() => {
                      setDraftBody((prev) => `${prev}\n\n- Attached Drive file: [${file.name}](/files/${file.id})\n`)
                      setDirty(true)
                      setShowLinkDrive(false)
                      toast(`Linked ${file.name}`)
                    })
                }}
              >
                <Paperclip size={14} /> <span>{file.name}</span>
              </button>
            ))}
          </div>
        </Modal>
      ) : null}
    </div>
  )
}
