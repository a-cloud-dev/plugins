import { useCallback, useEffect, useState } from 'react'
import { MessageSquare, Send, Trash2, Users } from 'lucide-react'
import { Button, IconButton, RowButton, StatusChip, TextareaField } from '@acloud/plugin-sdk'

export type TexComment = {
  id: number
  authorId: number | null
  author: string | null
  body: string
  createdAt: number
  canDelete: boolean
}

export type Collaborator = {
  userId: number
  displayName: string
  activePath: string
  line: number
}

type Props = {
  activePath: string
  activeLine: number
  collaborators: Collaborator[]
  call: <T = unknown>(action: string, payload?: unknown) => Promise<T>
  onJump: (path: string, line: number) => void
}

function parseAnchor(raw: string): { line: number | null; text: string } {
  const match = raw.match(/^\[line:(\d+)\]\s*([\s\S]*)$/)
  if (!match) return { line: null, text: raw }
  return { line: Number(match[1]), text: match[2] }
}

function formatTime(unix: number): string {
  try {
    return new Date(unix * 1000).toLocaleString(undefined, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' })
  } catch {
    return ''
  }
}

export function CommentsPanel({ activePath, activeLine, collaborators, call, onJump }: Props) {
  const [comments, setComments] = useState<TexComment[]>([])
  const [draft, setDraft] = useState('')
  const [loading, setLoading] = useState(false)
  const [busy, setBusy] = useState(false)

  const refresh = useCallback(async () => {
    setLoading(true)
    try {
      const list = await call<TexComment[]>('tex:comments.list', { path: activePath })
      setComments(Array.isArray(list) ? list : [])
    } catch {
      setComments([])
    } finally {
      setLoading(false)
    }
  }, [activePath, call])

  useEffect(() => {
    void refresh()
  }, [refresh])

  const submit = async () => {
    if (!draft.trim() || busy) return
    setBusy(true)
    try {
      const body = `[line:${activeLine}] ${draft.trim()}`
      const created = await call<TexComment>('tex:comments.add', { path: activePath, body })
      setComments(prev => [created, ...prev])
      setDraft('')
    } finally {
      setBusy(false)
    }
  }

  const remove = async (commentId: number) => {
    await call('tex:comments.delete', { path: activePath, commentId })
    setComments(prev => prev.filter(c => c.id !== commentId))
  }

  return <div className="side-panel">
    <div className="panel-title">
      <MessageSquare size={14} /> Review &amp; Comments
      <div className="spacer" />
      <StatusChip tone="neutral" label={`${comments.length}`} />
    </div>

    {collaborators.length > 0 && <div className="collab-presence-box">
      <div className="collab-heading"><Users size={13} /> Active now ({collaborators.length})</div>
      {collaborators.map(person => <RowButton
        key={person.userId}
        onClick={() => onJump(person.activePath, person.line)}
      >
        <span className="collab-dot" />
        <span className="outline-title">{person.displayName}</span>
        <span className="collab-loc">{person.activePath.split('/').pop()}:{person.line}</span>
      </RowButton>)}
    </div>}

    <div className="comment-composer">
      <TextareaField
        label={`Comment on ${activePath.split('/').pop()} · Line ${activeLine}`}
        value={draft}
        onChange={e => setDraft(e.target.value)}
        rows={3}
      />
      <Button variant="filled" compact disabled={busy || !draft.trim()} onClick={() => void submit()}>
        <Send size={13} /> Post comment
      </Button>
    </div>

    <div className="panel-list">
      {loading && !comments.length && <p className="panel-empty">Loading comments…</p>}
      {comments.map(comment => {
        const parsed = parseAnchor(comment.body)
        return <div className="comment-card" key={comment.id}>
          <div className="pkg-head">
            <span className="comment-author">{comment.author || 'Collaborator'}</span>
            <span className="comment-time">{formatTime(comment.createdAt)}</span>
          </div>
          <p className="comment-text">{parsed.text}</p>
          <div className="pkg-actions">
            {parsed.line && (
              <Button variant="tonal" compact onClick={() => onJump(activePath, parsed.line!)}>
                Line {parsed.line}
              </Button>
            )}
            <div className="spacer" />
            {comment.canDelete && (
              <IconButton icon={Trash2} label="Resolve comment" onClick={() => void remove(comment.id)} />
            )}
          </div>
        </div>
      })}
      {!loading && !comments.length && <p className="panel-empty">No review comments on this file yet. Select any line and add feedback for your collaborators.</p>}
    </div>
  </div>
}
