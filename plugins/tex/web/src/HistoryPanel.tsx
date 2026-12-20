import { useCallback, useEffect, useMemo, useState } from 'react'
import { History, RotateCcw } from 'lucide-react'
import { Button, RowButton, StatusChip } from '@acloud/plugin-sdk'

type FileVersion = {
  id: number
  size: number
  modifiedAt: number
}

type Props = {
  activePath: string
  currentText: string
  canEdit: boolean
  call: <T = unknown>(action: string, payload?: unknown) => Promise<T>
  onRestored: (path: string, text: string) => void
}

function formatTime(unix: number): string {
  try {
    return new Date(unix * 1000).toLocaleString(undefined, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' })
  } catch {
    return String(unix)
  }
}

function computeLineDiff(older: string, newer: string) {
  const oldLines = older.split('\n')
  const newLines = newer.split('\n')
  const oldSet = new Set(oldLines)
  const newSet = new Set(newLines)
  const out: { kind: 'same' | 'add' | 'del'; text: string }[] = []
  let i = 0
  let j = 0
  while (i < oldLines.length || j < newLines.length) {
    if (i < oldLines.length && j < newLines.length && oldLines[i] === newLines[j]) {
      out.push({ kind: 'same', text: oldLines[i] })
      i++
      j++
    } else if (i < oldLines.length && !newSet.has(oldLines[i])) {
      out.push({ kind: 'del', text: oldLines[i] })
      i++
    } else if (j < newLines.length && !oldSet.has(newLines[j])) {
      out.push({ kind: 'add', text: newLines[j] })
      j++
    } else {
      if (i < oldLines.length) { out.push({ kind: 'del', text: oldLines[i] }); i++ }
      if (j < newLines.length) { out.push({ kind: 'add', text: newLines[j] }); j++ }
    }
    if (out.length > 160) break
  }
  return out
}

export function HistoryPanel({ activePath, currentText, canEdit, call, onRestored }: Props) {
  const [versions, setVersions] = useState<FileVersion[]>([])
  const [selectedId, setSelectedId] = useState<number | null>(null)
  const [previewText, setPreviewText] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)
  const [restoring, setRestoring] = useState(false)

  const refresh = useCallback(async () => {
    setLoading(true)
    setSelectedId(null)
    setPreviewText(null)
    try {
      const list = await call<FileVersion[]>('tex:versions.list', { path: activePath })
      setVersions(Array.isArray(list) ? list : [])
    } catch {
      setVersions([])
    } finally {
      setLoading(false)
    }
  }, [activePath, call])

  useEffect(() => {
    void refresh()
  }, [refresh])

  const inspect = async (versionId: number) => {
    setSelectedId(versionId)
    setPreviewText(null)
    try {
      const res = await call<{ text: string }>('tex:versions.content', { versionId })
      setPreviewText(res.text)
    } catch {
      setPreviewText('')
    }
  }

  const restore = async (versionId: number) => {
    if (!canEdit || restoring) return
    setRestoring(true)
    try {
      const res = await call<{ path: string; text: string }>('tex:versions.restore', { path: activePath, versionId })
      onRestored(res.path, res.text)
      await refresh()
    } finally {
      setRestoring(false)
    }
  }

  const diff = useMemo(
    () => (previewText !== null ? computeLineDiff(previewText, currentText) : []),
    [previewText, currentText],
  )

  return <div className="side-panel">
    <div className="panel-title">
      <History size={14} /> Version History
      <div className="spacer" />
      <StatusChip tone="neutral" label={`${versions.length}`} />
    </div>

    <div className="panel-list">
      {loading && <p className="panel-empty">Loading saved snapshots…</p>}
      {versions.map((ver, idx) => (
        <div className="history-item" key={ver.id}>
          <RowButton
            aria-current={selectedId === ver.id ? 'true' : undefined}
            className={selectedId === ver.id ? 'bg-selected text-selected-foreground' : ''}
            onClick={() => void inspect(ver.id)}
          >
            <span className="outline-title">Revision #{versions.length - idx} · {formatTime(ver.modifiedAt)}</span>
            <span className="collab-loc">{ver.size} B</span>
          </RowButton>
          {selectedId === ver.id && previewText !== null && (
            <div className="history-diff">
              <div className="diff-lines">
                {diff.map((line, i) => (
                  <div key={i} className={'diff-line diff-' + line.kind}>
                    <span>{line.kind === 'add' ? '+' : line.kind === 'del' ? '−' : ' '}</span>
                    <span>{line.text || ' '}</span>
                  </div>
                ))}
              </div>
              {canEdit && (
                <Button variant="filled" compact disabled={restoring} onClick={() => void restore(ver.id)}>
                  <RotateCcw size={13} /> {restoring ? 'Restoring…' : 'Restore this snapshot'}
                </Button>
              )}
            </div>
          )}
        </div>
      ))}
      {!loading && !versions.length && <p className="panel-empty">Save changes to create version snapshots of {activePath.split('/').pop()}.</p>}
    </div>
  </div>
}
