import { useCallback, useEffect, useMemo, useState } from 'react'
import {
  Activity,
  BarChart3,
  Clock,
  FolderKanban,
  GanttChart,
  KanbanSquare,
  List,
  MessageSquare,
  Package,
  Paperclip,
  Plus,
  Search,
  Trash2,
} from 'lucide-react'
import {
  Button,
  Chip,
  EmptyState,
  Input,
  Modal,
  Select,
  Textarea,
  Toolbar,
  ToolbarDivider,
  usePlugin,
} from '@acloud/plugin-sdk'

type ProjectRow = { id: number; data: { name: string; key: string; description?: string } }
type IssueRow = {
  id: number
  data: {
    projectId: number
    code: string
    title: string
    description: string
    status: Status
    priority: Priority
    sprint: string
    release?: string
    assignee: string
    labels?: string[]
    loggedHours?: number
  }
}
type ReleaseRow = { id: number; data: { projectId: number; name: string; status: string; targetDate: string } }
type CommentRow = { id: number; createdAt: number; data: { issueId: number; author: string; body: string } }
type ActivityRow = { id: number; createdAt: number; data: { projectId: number; code: string; actor: string; summary: string } }
type TeamUser = { id: number; username: string; displayName: string }
type DriveFile = { id: number; name: string; isDir: boolean }
type Status = 'backlog' | 'in_progress' | 'review' | 'done'
type Priority = 'low' | 'medium' | 'high' | 'urgent'
type ViewMode = 'board' | 'list' | 'roadmap' | 'releases' | 'dashboard'
type QuickFilter = 'all' | 'high' | 'active' | 'unassigned'

const COLUMNS: Array<{ id: Status; label: string }> = [
  { id: 'backlog', label: 'Backlog' },
  { id: 'in_progress', label: 'In Progress' },
  { id: 'review', label: 'In Review' },
  { id: 'done', label: 'Done' },
]

function priorityTone(p: Priority): 'neutral' | 'primary' | 'warning' | 'danger' {
  if (p === 'urgent') return 'danger'
  if (p === 'high') return 'warning'
  if (p === 'medium') return 'primary'
  return 'neutral'
}

export function App() {
  const { call, toast } = usePlugin()
  const [projects, setProjects] = useState<ProjectRow[]>([])
  const [issues, setIssues] = useState<IssueRow[]>([])
  const [releases, setReleases] = useState<ReleaseRow[]>([])
  const [comments, setComments] = useState<CommentRow[]>([])
  const [activity, setActivity] = useState<ActivityRow[]>([])
  const [team, setTeam] = useState<TeamUser[]>([])
  const [driveFiles, setDriveFiles] = useState<DriveFile[]>([])
  const [activeProjectId, setActiveProjectId] = useState<number | null>(null)
  const [view, setView] = useState<ViewMode>('board')
  const [quickFilter, setQuickFilter] = useState<QuickFilter>('all')
  const [search, setSearch] = useState('')
  const [dragId, setDragId] = useState<number | null>(null)
  const [editing, setEditing] = useState<IssueRow | null>(null)
  const [commentText, setCommentText] = useState('')
  const [logHours, setLogHours] = useState('1')
  const [logNote, setLogNote] = useState('')
  const [showNewProject, setShowNewProject] = useState(false)
  const [projectName, setProjectName] = useState('')
  const [projectKey, setProjectKey] = useState('')
  const [showNewIssue, setShowNewIssue] = useState(false)
  const [newTitle, setNewTitle] = useState('')
  const [newPriority, setNewPriority] = useState<Priority>('medium')
  const [newSprint, setNewSprint] = useState('Sprint 1')
  const [newAssignee, setNewAssignee] = useState('')
  const [newReleaseName, setNewReleaseName] = useState('')
  const [newReleaseDate, setNewReleaseDate] = useState('')

  const load = useCallback(async () => {
    const res = await call<{
      projects: ProjectRow[]
      issues: IssueRow[]
      releases: ReleaseRow[]
      comments: CommentRow[]
      activity: ActivityRow[]
      users: TeamUser[]
      files: DriveFile[]
    }>('bootstrap')
    setProjects(res.projects ?? [])
    setIssues(res.issues ?? [])
    setReleases(res.releases ?? [])
    setComments(res.comments ?? [])
    setActivity(res.activity ?? [])
    setTeam(res.users ?? [])
    setDriveFiles((res.files ?? []).filter((f) => !f.isDir))
    setActiveProjectId((prev) => prev ?? res.projects?.[0]?.id ?? null)
  }, [call])

  useEffect(() => {
    void load().catch((e: Error) => toast(e.message))
  }, [load, toast])

  const activeProject = useMemo(() => projects.find((p) => p.id === activeProjectId) ?? null, [projects, activeProjectId])

  const projectIssues = useMemo(() => {
    const q = search.trim().toLowerCase()
    return issues.filter((issue) => {
      if (activeProjectId && issue.data.projectId !== activeProjectId) return false
      if (quickFilter === 'high' && issue.data.priority !== 'high' && issue.data.priority !== 'urgent') return false
      if (quickFilter === 'active' && issue.data.status !== 'in_progress' && issue.data.status !== 'review') return false
      if (quickFilter === 'unassigned' && issue.data.assignee) return false
      if (!q) return true
      return (
        issue.data.title.toLowerCase().includes(q) ||
        issue.data.code.toLowerCase().includes(q) ||
        issue.data.assignee.toLowerCase().includes(q)
      )
    })
  }, [issues, activeProjectId, quickFilter, search])

  const projectReleases = useMemo(
    () => releases.filter((r) => r.data.projectId === activeProjectId),
    [releases, activeProjectId],
  )
  const projectActivity = useMemo(
    () => activity.filter((a) => a.data.projectId === activeProjectId).slice(0, 20),
    [activity, activeProjectId],
  )

  const sprints = useMemo(() => {
    const map = new Map<string, IssueRow[]>()
    for (const issue of projectIssues) {
      const s = issue.data.sprint || 'Backlog'
      const list = map.get(s) ?? []
      list.push(issue)
      map.set(s, list)
    }
    return Array.from(map.entries())
  }, [projectIssues])

  const totalHours = useMemo(
    () => projectIssues.reduce((sum, i) => sum + (i.data.loggedHours ?? 0), 0),
    [projectIssues],
  )

  const moveIssue = async (id: number, status: Status) => {
    setIssues((prev) => prev.map((it) => (it.id === id ? { ...it, data: { ...it.data, status } } : it)))
    await call('issue.update', { id, status })
    await load()
  }

  return (
    <div className="ac-app">
      <aside className="ac-sidebar">
        <div className="ac-row" style={{ padding: '12px 12px 8px', justifyContent: 'space-between' }}>
          <div className="ac-row" style={{ gap: 8, fontWeight: 600 }}>
            <FolderKanban size={17} color="var(--color-primary)" />
            <span>Projects</span>
          </div>
          <Button variant="tonal" compact onClick={() => setShowNewProject(true)}><Plus size={14} /> Project</Button>
        </div>
        <div className="ac-scroll ac-col" style={{ padding: 8, gap: 2 }}>
          {projects.map((p) => (
            <button key={p.id} type="button" className={`ac-nav-item ${activeProjectId === p.id ? 'ac-nav-item-active' : ''}`} onClick={() => setActiveProjectId(p.id)}>
              <Chip tone={activeProjectId === p.id ? 'primary' : 'neutral'}>{p.data.key}</Chip>
              <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{p.data.name}</span>
            </button>
          ))}
        </div>
      </aside>

      <main className="ac-col" style={{ flex: 1 }}>
        <Toolbar>
          <Button variant="text" compact active={view === 'board'} onClick={() => setView('board')}><KanbanSquare size={14} /> Board</Button>
          <Button variant="text" compact active={view === 'list'} onClick={() => setView('list')}><List size={14} /> List</Button>
          <Button variant="text" compact active={view === 'roadmap'} onClick={() => setView('roadmap')}><GanttChart size={14} /> Sprints</Button>
          <Button variant="text" compact active={view === 'releases'} onClick={() => setView('releases')}><Package size={14} /> Releases</Button>
          <Button variant="text" compact active={view === 'dashboard'} onClick={() => setView('dashboard')}><BarChart3 size={14} /> Reports</Button>
          <ToolbarDivider />
          <Select value={quickFilter} onChange={(e) => setQuickFilter(e.target.value as QuickFilter)} style={{ width: 126, height: 30, padding: '2px 8px' }}>
            <option value="all">All issues</option>
            <option value="high">High & Urgent</option>
            <option value="active">Active work</option>
            <option value="unassigned">Unassigned</option>
          </Select>
          <div style={{ position: 'relative', width: 180 }}>
            <Search size={13} style={{ position: 'absolute', left: 9, top: 9, opacity: 0.55 }} />
            <Input placeholder="Search..." value={search} onChange={(e) => setSearch(e.target.value)} style={{ paddingLeft: 26, height: 30 }} />
          </div>
          <div style={{ flex: 1 }} />
          <Chip><Clock size={11} /> {totalHours.toFixed(1)}h</Chip>
          <Button variant="filled" compact disabled={!activeProject} onClick={() => setShowNewIssue(true)}>
            <Plus size={14} /> New issue
          </Button>
        </Toolbar>

        {!activeProject ? (
          <EmptyState icon={<FolderKanban size={36} />} title="Create your first project" action={<Button variant="filled" onClick={() => setShowNewProject(true)}>New project</Button>} />
        ) : view === 'board' ? (
          <div className="ac-scroll" style={{ padding: 16 }}>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(4, minmax(220px, 1fr))', gap: 12, height: '100%' }}>
              {COLUMNS.map((col) => {
                const colItems = projectIssues.filter((i) => i.data.status === col.id)
                return (
                  <div
                    key={col.id}
                    onDragOver={(e) => e.preventDefault()}
                    onDrop={() => { if (dragId !== null) void moveIssue(dragId, col.id); setDragId(null) }}
                    className="ac-col"
                    style={{ background: 'var(--color-sidebar)', border: '1px solid var(--color-border)', borderRadius: 10, padding: 10, gap: 8 }}
                  >
                    <div className="ac-row" style={{ justifyContent: 'space-between', padding: '2px 4px' }}>
                      <span style={{ fontWeight: 600, fontSize: 13 }}>{col.label}</span>
                      <Chip>{colItems.length}</Chip>
                    </div>
                    <div className="ac-scroll ac-col" style={{ gap: 8 }}>
                      {colItems.map((issue) => (
                        <div key={issue.id} draggable onDragStart={() => setDragId(issue.id)} onClick={() => setEditing(issue)} className="ac-card" style={{ cursor: 'pointer', padding: 11, display: 'flex', flexDirection: 'column', gap: 8 }}>
                          <div className="ac-row" style={{ justifyContent: 'space-between' }}>
                            <span className="ac-muted" style={{ fontSize: 11, fontWeight: 600 }}>{issue.data.code}</span>
                            <Chip tone={priorityTone(issue.data.priority)}>{issue.data.priority}</Chip>
                          </div>
                          <div style={{ fontWeight: 500, fontSize: 13.5 }}>{issue.data.title}</div>
                          <div className="ac-row" style={{ justifyContent: 'space-between', fontSize: 11 }}>
                            <span className="ac-muted">{issue.data.sprint}</span>
                            <div className="ac-row" style={{ gap: 4 }}>
                              {(issue.data.loggedHours ?? 0) > 0 ? <Chip>{issue.data.loggedHours}h</Chip> : null}
                              {issue.data.assignee ? <Chip>{issue.data.assignee}</Chip> : null}
                            </div>
                          </div>
                        </div>
                      ))}
                    </div>
                  </div>
                )
              })}
            </div>
          </div>
        ) : view === 'list' ? (
          <div className="ac-scroll" style={{ padding: 16 }}>
            <table style={{ width: '100%', borderCollapse: 'collapse', fontSize: 13 }}>
              <thead>
                <tr style={{ textAlign: 'left', borderBottom: '1px solid var(--color-border)' }}>
                  <th style={{ padding: 8 }}>Key</th><th style={{ padding: 8 }}>Title</th><th style={{ padding: 8 }}>Status</th><th style={{ padding: 8 }}>Priority</th><th style={{ padding: 8 }}>Sprint</th><th style={{ padding: 8 }}>Logged</th><th style={{ padding: 8 }}>Assignee</th>
                </tr>
              </thead>
              <tbody>
                {projectIssues.map((issue) => (
                  <tr key={issue.id} onClick={() => setEditing(issue)} style={{ borderBottom: '1px solid var(--color-border)', cursor: 'pointer' }}>
                    <td style={{ padding: 8, fontWeight: 600 }}>{issue.data.code}</td>
                    <td style={{ padding: 8 }}>{issue.data.title}</td>
                    <td style={{ padding: 8 }}><Chip>{issue.data.status.replace('_', ' ')}</Chip></td>
                    <td style={{ padding: 8 }}><Chip tone={priorityTone(issue.data.priority)}>{issue.data.priority}</Chip></td>
                    <td style={{ padding: 8 }}>{issue.data.sprint}</td>
                    <td style={{ padding: 8 }}>{(issue.data.loggedHours ?? 0).toFixed(1)}h</td>
                    <td style={{ padding: 8 }}>{issue.data.assignee || '—'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ) : view === 'roadmap' ? (
          <div className="ac-scroll ac-col" style={{ padding: 18, gap: 14 }}>
            {sprints.map(([sprint, items]) => {
              const done = items.filter((i) => i.data.status === 'done').length
              const pct = items.length ? Math.round((done / items.length) * 100) : 0
              return (
                <div key={sprint} className="ac-card ac-col" style={{ gap: 10 }}>
                  <div className="ac-row" style={{ justifyContent: 'space-between' }}>
                    <span style={{ fontWeight: 600, fontSize: 15 }}>{sprint}</span>
                    <Chip tone={pct === 100 ? 'success' : 'primary'}>{done}/{items.length} done ({pct}%)</Chip>
                  </div>
                  <div style={{ height: 6, borderRadius: 99, background: 'var(--color-muted)', overflow: 'hidden' }}>
                    <div style={{ width: `${pct}%`, height: '100%', background: 'var(--color-primary)' }} />
                  </div>
                  {items.map((issue) => (
                    <div key={issue.id} className="ac-row" onClick={() => setEditing(issue)} style={{ justifyContent: 'space-between', padding: '6px 8px', borderRadius: 6, cursor: 'pointer', background: 'var(--color-sidebar)' }}>
                      <div className="ac-row" style={{ gap: 8 }}><span className="ac-muted" style={{ fontSize: 12, fontWeight: 600 }}>{issue.data.code}</span><span>{issue.data.title}</span></div>
                      <Chip tone={issue.data.status === 'done' ? 'success' : 'neutral'}>{issue.data.status}</Chip>
                    </div>
                  ))}
                </div>
              )
            })}
          </div>
        ) : view === 'releases' ? (
          <div className="ac-scroll ac-col" style={{ padding: 18, gap: 14 }}>
            <div className="ac-card ac-row" style={{ gap: 8 }}>
              <Input placeholder="Release name (e.g. v2.0)" value={newReleaseName} onChange={(e) => setNewReleaseName(e.target.value)} />
              <Input type="date" value={newReleaseDate} onChange={(e) => setNewReleaseDate(e.target.value)} style={{ width: 170 }} />
              <Button
                variant="filled"
                compact
                onClick={() => {
                  if (!newReleaseName.trim() || !activeProject) return
                  void call('release.create', { projectId: activeProject.id, name: newReleaseName.trim(), targetDate: newReleaseDate }).then(() => {
                    setNewReleaseName(''); setNewReleaseDate(''); toast('Release added'); return load()
                  })
                }}
              >
                <Plus size={14} /> Add release
              </Button>
            </div>
            {projectReleases.map((rel) => {
              const relIssues = projectIssues.filter((i) => i.data.release === rel.data.name)
              const done = relIssues.filter((i) => i.data.status === 'done').length
              const pct = relIssues.length ? Math.round((done / relIssues.length) * 100) : 0
              return (
                <div key={rel.id} className="ac-card ac-col" style={{ gap: 8 }}>
                  <div className="ac-row" style={{ justifyContent: 'space-between' }}>
                    <div className="ac-row" style={{ gap: 8 }}>
                      <Package size={16} color="var(--color-primary)" />
                      <strong>{rel.data.name}</strong>
                      {rel.data.targetDate ? <span className="ac-muted" style={{ fontSize: 12 }}>Target: {rel.data.targetDate}</span> : null}
                    </div>
                    <Chip tone={rel.data.status === 'released' ? 'success' : 'primary'}>{rel.data.status} · {pct}%</Chip>
                  </div>
                  <div style={{ height: 6, borderRadius: 99, background: 'var(--color-muted)', overflow: 'hidden' }}>
                    <div style={{ width: `${pct}%`, height: '100%', background: 'var(--color-primary)' }} />
                  </div>
                </div>
              )
            })}
          </div>
        ) : (
          <div className="ac-scroll ac-col" style={{ padding: 18, gap: 14 }}>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(4, 1fr)', gap: 12 }}>
              {COLUMNS.map((c) => (
                <div key={c.id} className="ac-card">
                  <div className="ac-muted" style={{ fontSize: 12 }}>{c.label}</div>
                  <div style={{ fontSize: 28, fontWeight: 700 }}>{projectIssues.filter((i) => i.data.status === c.id).length}</div>
                </div>
              ))}
            </div>
            <div className="ac-card ac-col" style={{ gap: 8 }}>
              <div className="ac-row" style={{ gap: 6, fontWeight: 600 }}><Activity size={15} /> Recent Activity</div>
              {projectActivity.length === 0 ? <span className="ac-muted">No activity recorded yet.</span> : projectActivity.map((a) => (
                <div key={a.id} className="ac-row" style={{ justifyContent: 'space-between', fontSize: 13, padding: '4px 0', borderBottom: '1px solid var(--color-border)' }}>
                  <span><strong>{a.data.actor}</strong> — {a.data.summary}</span>
                  <span className="ac-muted" style={{ fontSize: 11 }}>{new Date(a.createdAt * 1000).toLocaleTimeString()}</span>
                </div>
              ))}
            </div>
          </div>
        )}
      </main>

      {showNewProject ? (
        <Modal title="New project" onClose={() => setShowNewProject(false)} actions={<><Button onClick={() => setShowNewProject(false)}>Cancel</Button><Button variant="filled" onClick={() => void call('project.create', { name: projectName.trim(), key: (projectKey.trim() || projectName.trim().slice(0, 4)).toUpperCase() }).then(() => { setShowNewProject(false); setProjectName(''); setProjectKey(''); return load() })}>Create</Button></>}>
          <Input placeholder="Project name" value={projectName} onChange={(e) => setProjectName(e.target.value)} />
          <Input placeholder="Key (e.g. ENG)" value={projectKey} onChange={(e) => setProjectKey(e.target.value)} />
        </Modal>
      ) : null}

      {showNewIssue ? (
        <Modal title="Create issue" onClose={() => setShowNewIssue(false)} actions={<><Button onClick={() => setShowNewIssue(false)}>Cancel</Button><Button variant="filled" onClick={() => { if (!activeProject || !newTitle.trim()) return; void call('issue.create', { projectId: activeProject.id, projectKey: activeProject.data.key, title: newTitle.trim(), priority: newPriority, sprint: newSprint, assignee: newAssignee }).then(() => { setShowNewIssue(false); setNewTitle(''); return load() }) }}>Create</Button></>}>
          <Input placeholder="Issue title" value={newTitle} onChange={(e) => setNewTitle(e.target.value)} />
          <div className="ac-row" style={{ gap: 8 }}>
            <Select value={newPriority} onChange={(e) => setNewPriority(e.target.value as Priority)}>
              <option value="low">Low</option><option value="medium">Medium</option><option value="high">High</option><option value="urgent">Urgent</option>
            </Select>
            <Input placeholder="Sprint" value={newSprint} onChange={(e) => setNewSprint(e.target.value)} />
          </div>
          <Select value={newAssignee} onChange={(e) => setNewAssignee(e.target.value)}>
            <option value="">Unassigned</option>
            {team.map((u) => <option key={u.id} value={u.displayName || u.username}>{u.displayName || u.username}</option>)}
          </Select>
        </Modal>
      ) : null}

      {editing ? (
        <Modal
          title={`${editing.data.code} — Details`}
          onClose={() => setEditing(null)}
          actions={
            <>
              <Button variant="text" onClick={() => void call('issue.delete', { id: editing.id }).then(() => { setEditing(null); return load() })}><Trash2 size={14} /> Delete</Button>
              <div style={{ flex: 1 }} />
              <Button onClick={() => setEditing(null)}>Cancel</Button>
              <Button variant="filled" onClick={() => void call('issue.update', { id: editing.id, ...editing.data }).then(() => { setEditing(null); toast('Saved'); return load() })}>Save</Button>
            </>
          }
        >
          <Input value={editing.data.title} onChange={(e) => setEditing({ ...editing, data: { ...editing.data, title: e.target.value } })} />
          <Textarea rows={3} placeholder="Description..." value={editing.data.description} onChange={(e) => setEditing({ ...editing, data: { ...editing.data, description: e.target.value } })} />
          <div className="ac-row" style={{ gap: 8 }}>
            <Select value={editing.data.status} onChange={(e) => setEditing({ ...editing, data: { ...editing.data, status: e.target.value as Status } })}>
              {COLUMNS.map((c) => <option key={c.id} value={c.id}>{c.label}</option>)}
            </Select>
            <Select value={editing.data.priority} onChange={(e) => setEditing({ ...editing, data: { ...editing.data, priority: e.target.value as Priority } })}>
              <option value="low">Low</option><option value="medium">Medium</option><option value="high">High</option><option value="urgent">Urgent</option>
            </Select>
          </div>
          <div className="ac-row" style={{ gap: 6 }}>
            <Input type="number" step="0.5" value={logHours} onChange={(e) => setLogHours(e.target.value)} style={{ width: 80 }} />
            <Input placeholder="Worklog note..." value={logNote} onChange={(e) => setLogNote(e.target.value)} />
            <Button variant="tonal" compact onClick={() => void call('worklog.add', { issueId: editing.id, hours: Number(logHours) || 0, note: logNote }).then(() => { setLogNote(''); toast('Worklog added'); return load() })}>
              <Clock size={12} /> Log
            </Button>
          </div>
          <div className="ac-col" style={{ gap: 4 }}>
            <div className="ac-row" style={{ gap: 6, fontSize: 12, fontWeight: 600 }}><MessageSquare size={12} /> Comments ({comments.filter((c) => c.data.issueId === editing.id).length})</div>
            {comments.filter((c) => c.data.issueId === editing.id).map((c) => (
              <div key={c.id} style={{ fontSize: 12, background: 'var(--color-muted)', padding: '5px 8px', borderRadius: 6 }}>
                <strong>{c.data.author}:</strong> {c.data.body}
              </div>
            ))}
            <div className="ac-row" style={{ gap: 6 }}>
              <Input placeholder="Add comment..." value={commentText} onChange={(e) => setCommentText(e.target.value)} />
              <Button variant="outlined" compact onClick={() => { if (!commentText.trim()) return; void call('comment.create', { issueId: editing.id, body: commentText.trim() }).then(() => { setCommentText(''); return load() }) }}>Post</Button>
            </div>
          </div>
          {driveFiles.length > 0 ? (
            <div className="ac-row" style={{ gap: 6, flexWrap: 'wrap' }}>
              {driveFiles.slice(0, 3).map((f) => (
                <Button key={f.id} variant="outlined" compact onClick={() => void call('issue.link_file', { issueId: editing.id, fileId: f.id, title: `${editing.data.code}: ${editing.data.title}` }).then(() => toast(`Linked ${f.name}`))}>
                  <Paperclip size={12} /> {f.name}
                </Button>
              ))}
            </div>
          ) : null}
        </Modal>
      ) : null}
    </div>
  )
}
