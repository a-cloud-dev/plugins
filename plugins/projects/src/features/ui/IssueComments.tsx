import type { IssueActivityView, IssueCommentView } from '@/types/api'
import { RichField } from '@/features/richtext'
import { Avatar } from '@/ui/Avatar'
import { IconButton } from '@/ui/Button'
import { projectsApi } from '../data/projectsApi'
import { act } from '../model/act'
import { useFormatter } from '../model/format'
import { richLabels, richSource } from '../model/rich'
import { useScope } from '../state/context'
import { Trash2Icon } from 'lucide-react'

type Props = { issueId: number; comments: IssueCommentView[]; activity: IssueActivityView[]; mode: 'comments' | 'activity' }

function Comment({ comment }: { comment: IssueCommentView }) {
  const { t, project, canEdit } = useScope()
  const format = useFormatter()
  const me = comment.authorId
  return (
    <div className="flex gap-3">
      <Avatar name={comment.authorName ?? '?'} id={me ?? 0} size={24} />
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <span className="text-sm font-semibold">{comment.authorName ?? t('prj.deletedUser')}</span>
          <span className="text-xs text-subtle">{format.dateTime(comment.createdAt)}{comment.editedAt ? ` · ${t('prj.comment.edited')}` : ''}</span>
          {canEdit ? <span className="ml-auto"><IconButton small icon={Trash2Icon} label={t('prj.delete')} onClick={() => void act(() => projectsApi.deleteComment(comment.id))} /></span> : null}
        </div>
        <RichField value={comment.body} version={`${comment.id}:${comment.editedAt ?? 0}`} labels={richLabels(t, t('prj.comment.field'))} source={richSource(t, project.id)} readOnly={!canEdit} onSave={async (body) => { if (body) await act(() => projectsApi.editComment(comment.id, { body })) }} />
      </div>
    </div>
  )
}

export function IssueComments({ issueId, comments, activity, mode }: Props) {
  const { t, project, canEdit } = useScope()
  const format = useFormatter()
  if (mode === 'activity') {
    return (
      <div className="grid gap-2">
        {activity.map((entry) => (
          <p key={entry.id} className="text-sm text-muted-foreground">
            <b>{entry.actorName ?? t('prj.deletedUser')}</b> {entry.field === 'created' ? t('prj.activity.created') : t('prj.activity.changed', { field: entry.field, from: entry.oldValue ?? '–', to: entry.newValue ?? '–' })} · {format.dateTime(entry.at)}
          </p>
        ))}
      </div>
    )
  }
  return (
    <div className="grid gap-4">
      {canEdit ? (
        <RichField value={null} version={comments.length} labels={richLabels(t, t('prj.comment.add'))} source={richSource(t, project.id)} resetOnSave onSave={async (body) => { if (body) await act(() => projectsApi.comment(issueId, { body })) }} />
      ) : null}
      {comments.length === 0 ? <p className="text-sm text-muted-foreground">{t('prj.comment.none')}</p> : [...comments].reverse().map((comment) => <Comment key={comment.id} comment={comment} />)}
    </div>
  )
}
