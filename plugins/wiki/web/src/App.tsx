import { useCallback, useEffect, useMemo, useState } from 'react'
import {
  BookOpen,
  Columns2,
  Eye,
  FileText,
  FolderPlus,
  History,
  Paperclip,
  Pencil,
  Plus,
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

type SpaceRow = {
  id: number
  data: { name: string; key: string; description?: string }
}

type PageRow = {
  id: number
  updatedAt: number
  data: {
    spaceId: number
    parentId: number | null
    title: string
    body: string
    starred?: boolean
    labels?: string[]
  }
}

type RevisionRow = {
  id: number
  createdAt: number
  data: { pageId: number; title: string; body: string }
}

type DriveFile = { id: number; name: string; isDir: boolean }

type BootstrapResp = {
  spaces: SpaceRow[]
  pages: PageRow[]
  files: DriveFile[]
}

export function App() {
  const { call, toast, navigate } = usePlugin()
  const [spaces, setSpaces] = useState<SpaceRow[]>([])
  const [pages, setPages] = useState<PageRow[]>([])
  const [driveFiles, setDriveFiles] = useState<DriveFile[]>([])
  const [activeSpaceId, setActiveSpaceId] = useState<number | null>(null)
  const [activePageId, setActivePageId] = useState<number | null>(null)
  const [search, setSearch] = useState('')
  const [starredOnly, setStarredOnly] = useState(false)
  const [mode, setMode] = useState<'read' | 'split' | 'edit'>('read')
  const [draftTitle, setDraftTitle] = useState('')
  const [draftBody, setDraftBody] = useState('')
  const [dirty, setDirty] = useState(false)
  const [saving, setSaving] = useState(false)
  const [showNewSpace, setShowNewSpace] = useState(false)
  const [spaceName, setSpaceName] = useState('')
  const [spaceKey, setSpaceKey] = useState('')
  const [revisions, setRevisions] = useState<RevisionRow[] | null>(null)
  const [showLinkDrive, setShowLinkDrive] = useState(false)

  const load = useCallback(async () => {
    const res = await call<BootstrapResp>('bootstrap')
    setSpaces(res.spaces ?? [])
    setPages(res.pages ?? [])
    setDriveFiles((res.files ?? []).filter((f) => !f.isDir))
    setActiveSpaceId((prev) => prev ?? res.spaces?.[0]?.id ?? null)
    setActivePageId((prev) => prev ?? res.pages?.[0]?.id ?? null)
  }, [call])

  useEffect(() => {
    void load().catch((e: Error) => toast(e.message))
  }, [load, toast])

  const activePage = useMemo(() => pages.find((p) => p.id === activePageId) ?? null, [pages, activePageId])

  useEffect(() => {
    if (activePage) {
      setDraftTitle(activePage.data.title)
      setDraftBody(activePage.data.body)
      setDirty(false)
    }
  }, [activePage])

  const filteredPages = useMemo(() => {
    const q = search.trim().toLowerCase()
    return pages.filter((p) => {
      if (activeSpaceId && p.data.spaceId !== activeSpaceId) return false
      if (starredOnly && !p.data.starred) return false
      if (!q) return true
      return p.data.title.toLowerCase().includes(q) || p.data.body.toLowerCase().includes(q)
    })
  }, [pages, activeSpaceId, starredOnly, search])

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

  const createPage = async () => {
    if (!activeSpaceId) return
    const res = await call<{ item?: PageRow }>('page.create', {
      spaceId: activeSpaceId,
      parentId: null,
      title: 'Untitled page',
      body: '# Untitled page\n\nStart writing...\n',
    })
    await load()
    if (res.item) {
      setActivePageId(res.item.id)
      setMode('split')
    }
    toast('Page created')
  }

  const savePage = async () => {
    if (!activePage || saving) return
    setSaving(true)
    try {
      await call('page.update', { id: activePage.id, title: draftTitle, body: draftBody })
      await load()
      setDirty(false)
      toast('Page saved')
    } finally {
      setSaving(false)
    }
  }

  const toggleStar = async () => {
    if (!activePage) return
    await call('page.update', { id: activePage.id, starred: !activePage.data.starred })
    await load()
  }

  const deletePage = async () => {
    if (!activePage) return
    await call('page.delete', { id: activePage.id })
    setActivePageId(null)
    await load()
    toast('Page deleted')
  }

  const openHistory = async () => {
    if (!activePage) return
    const res = await call<{ revisions: RevisionRow[] }>('page.revisions', { pageId: activePage.id })
    setRevisions(res.revisions ?? [])
  }

  const linkDriveFile = async (file: DriveFile) => {
    if (!activePage) return
    await call('page.link_file', { pageId: activePage.id, fileId: file.id, title: `${activePage.data.title} ↔ ${file.name}` })
    setDraftBody((prev) => `${prev}\n\n- Attached Drive file: [${file.name}](/files/${file.id})\n`)
    setDirty(true)
    setShowLinkDrive(false)
    toast(`Linked ${file.name}`)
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
            <Input
              placeholder="Search pages..."
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              style={{ paddingLeft: 28 }}
            />
          </div>
        </div>

        <div style={{ padding: '0 8px 8px', display: 'flex', gap: 4, flexWrap: 'wrap' }}>
          {spaces.map((space) => (
            <Button
              key={space.id}
              variant={activeSpaceId === space.id ? 'tonal' : 'text'}
              compact
              onClick={() => setActiveSpaceId(space.id)}
            >
              {space.data.name}
            </Button>
          ))}
        </div>

        <div className="ac-row" style={{ padding: '4px 12px', justifyContent: 'space-between' }}>
          <Button variant="text" compact active={starredOnly} onClick={() => setStarredOnly((v) => !v)}>
            <Star size={13} />
            Starred
          </Button>
          <Button variant="filled" compact onClick={() => void createPage()}>
            <Plus size={14} />
            New page
          </Button>
        </div>

        <div className="ac-scroll ac-col" style={{ padding: 8, gap: 2 }}>
          {filteredPages.map((page) => (
            <button
              key={page.id}
              type="button"
              className={`ac-nav-item ${activePageId === page.id ? 'ac-nav-item-active' : ''}`}
              onClick={() => setActivePageId(page.id)}
            >
              <FileText size={14} style={{ flexShrink: 0 }} />
              <span style={{ flex: 1, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                {page.data.title}
              </span>
              {page.data.starred ? <Star size={12} fill="currentColor" /> : null}
            </button>
          ))}
          {filteredPages.length === 0 ? (
            <div className="ac-muted" style={{ padding: 12, fontSize: 12 }}>
              No pages in this space yet.
            </div>
          ) : null}
        </div>
      </aside>

      <main className="ac-col" style={{ flex: 1 }}>
        {activePage ? (
          <>
            <Toolbar>
              <Button variant="text" compact active={mode === 'read'} onClick={() => setMode('read')}>
                <Eye size={14} />
                Read
              </Button>
              <Button variant="text" compact active={mode === 'split'} onClick={() => setMode('split')}>
                <Columns2 size={14} />
                Split
              </Button>
              <Button variant="text" compact active={mode === 'edit'} onClick={() => setMode('edit')}>
                <Pencil size={14} />
                Edit
              </Button>
              <ToolbarDivider />
              <Button variant="text" iconOnly active={Boolean(activePage.data.starred)} onClick={() => void toggleStar()} title="Star">
                <Star size={15} fill={activePage.data.starred ? 'currentColor' : 'none'} />
              </Button>
              <Button variant="text" compact onClick={() => void openHistory()}>
                <History size={14} />
                History
              </Button>
              <Button variant="text" compact onClick={() => setShowLinkDrive(true)}>
                <Paperclip size={14} />
                Link Drive
              </Button>
              <div style={{ flex: 1 }} />
              {dirty ? <Chip tone="warning">Unsaved</Chip> : <Chip tone="success">Saved</Chip>}
              <Button variant="filled" compact disabled={!dirty || saving} onClick={() => void savePage()}>
                <Save size={14} />
                Save
              </Button>
              <Button variant="text" iconOnly onClick={() => void deletePage()} title="Delete page">
                <Trash2 size={15} />
              </Button>
            </Toolbar>

            <div className="ac-row" style={{ flex: 1, minHeight: 0, alignItems: 'stretch' }}>
              {mode !== 'read' ? (
                <div className="ac-col" style={{ flex: 1, borderRight: mode === 'split' ? '1px solid var(--color-border)' : 'none', padding: 20, gap: 12 }}>
                  <Input
                    value={draftTitle}
                    onChange={(e) => {
                      setDraftTitle(e.target.value)
                      setDirty(true)
                    }}
                    style={{ fontSize: 20, fontWeight: 600, border: 0, padding: '4px 0', borderBottom: '1px solid var(--color-border)', borderRadius: 0 }}
                  />
                  <textarea
                    value={draftBody}
                    onChange={(e) => {
                      setDraftBody(e.target.value)
                      setDirty(true)
                    }}
                    style={{
                      flex: 1,
                      border: 0,
                      outline: 'none',
                      resize: 'none',
                      background: 'transparent',
                      color: 'var(--color-foreground)',
                      fontFamily: 'ui-monospace, SFMono-Regular, Menlo, monospace',
                      fontSize: 13.5,
                      lineHeight: 1.65,
                    }}
                  />
                </div>
              ) : null}

              {mode !== 'edit' ? (
                <div className="ac-scroll" style={{ flex: 1, padding: '28px 40px' }}>
                  <div style={{ maxWidth: 780, margin: '0 auto' }}>
                    <h1 style={{ margin: '0 0 18px', fontSize: 30, fontWeight: 700 }}>{draftTitle}</h1>
                    <MarkdownView source={draftBody} />
                  </div>
                </div>
              ) : null}
            </div>
          </>
        ) : (
          <EmptyState
            icon={<BookOpen size={36} />}
            title="Select or create a page"
            description="Build living documentation for your team, linked directly to a.cloud Drive."
            action={
              <Button variant="filled" onClick={() => void createPage()}>
                <Plus size={15} />
                Create first page
              </Button>
            }
          />
        )}
      </main>

      {showNewSpace ? (
        <Modal
          title="Create space"
          onClose={() => setShowNewSpace(false)}
          actions={
            <>
              <Button onClick={() => setShowNewSpace(false)}>Cancel</Button>
              <Button variant="filled" onClick={() => void createSpace()}>
                Create
              </Button>
            </>
          }
        >
          <Input placeholder="Space name (e.g. Engineering)" value={spaceName} onChange={(e) => setSpaceName(e.target.value)} />
          <Input placeholder="Key (e.g. ENG)" value={spaceKey} onChange={(e) => setSpaceKey(e.target.value)} />
        </Modal>
      ) : null}

      {revisions ? (
        <Modal title="Page revisions" onClose={() => setRevisions(null)}>
          <div className="ac-col" style={{ gap: 8, maxHeight: 320, overflow: 'auto' }}>
            {revisions.length === 0 ? (
              <span className="ac-muted">No previous revisions yet.</span>
            ) : (
              revisions.map((rev) => (
                <div key={rev.id} className="ac-card ac-row" style={{ justifyContent: 'space-between', padding: 10 }}>
                  <div>
                    <div style={{ fontWeight: 600, fontSize: 13 }}>{rev.data.title}</div>
                    <div className="ac-muted" style={{ fontSize: 11 }}>
                      {new Date(rev.createdAt * 1000).toLocaleString()}
                    </div>
                  </div>
                  <Button
                    variant="tonal"
                    compact
                    onClick={() => {
                      setDraftTitle(rev.data.title)
                      setDraftBody(rev.data.body)
                      setDirty(true)
                      setRevisions(null)
                      toast('Revision loaded — click Save to restore')
                    }}
                  >
                    Restore
                  </Button>
                </div>
              ))
            )}
          </div>
        </Modal>
      ) : null}

      {showLinkDrive ? (
        <Modal title="Attach Drive file" onClose={() => setShowLinkDrive(false)}>
          <div className="ac-col" style={{ gap: 6, maxHeight: 320, overflow: 'auto' }}>
            {driveFiles.length === 0 ? (
              <div className="ac-col" style={{ gap: 8 }}>
                <span className="ac-muted">No files in your Drive root yet.</span>
                <Button variant="tonal" compact onClick={() => navigate('/files')}>
                  Open Drive
                </Button>
              </div>
            ) : (
              driveFiles.map((file) => (
                <button key={file.id} type="button" className="ac-nav-item" onClick={() => void linkDriveFile(file)}>
                  <Paperclip size={14} />
                  <span>{file.name}</span>
                </button>
              ))
            )}
          </div>
        </Modal>
      ) : null}
    </div>
  )
}
