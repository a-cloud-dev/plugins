import { useState } from 'react'
import { usePage } from '@inertiajs/react'
import { useFormat, useT } from '@/i18n'
import { Avatar } from '@/ui/Avatar'
import { Frame } from '@/ui/Box'
import { Button, IconButton } from '@/ui/Button'
import { Empty } from '@/ui/Empty'
import { InlineInput } from '@/ui/kit'
import { cn } from '@/ui/cn'
import { ResizablePane } from '@/ui/ResizablePane'
import type { WikiComment } from '@/types/api'
import { send } from '../data/api'
import { readAnchor, type Anchor } from '../model/anchors'
import { MessageSquareIcon, Trash2Icon, XIcon } from 'lucide-react'

type Props = { pageId: number; comments: readonly WikiComment[]; canComment: boolean; admin: boolean; draft: Anchor | null; active: number | null; onActive: (id: number | null) => void; onDraftDone: () => void; onClose: () => void }

export function CommentsPanel({ pageId, comments, canComment, admin, draft, active, onActive, onDraftDone, onClose }: Props) {
  const t = useT()
  const roots: WikiComment[] = []
  const repliesByParent = new Map<number, WikiComment[]>()
  for (const comment of comments) {
    if (comment.parentId === null) {
      roots.push(comment)
    } else {
      const list = repliesByParent.get(comment.parentId)
      if (list) list.push(comment)
      else repliesByParent.set(comment.parentId, [comment])
    }
  }
  const open = roots.filter((comment) => comment.resolvedAt === null)
  const done = roots.filter((comment) => comment.resolvedAt !== null)
  const [showDone, setShowDone] = useState(false)
  const thread = (root: WikiComment, selected: boolean) => <Thread key={root.id} root={root} replies={repliesByParent.get(root.id) ?? []} canComment={canComment} admin={admin} selected={selected} onSelect={() => onActive(root.id)} />
  return (
    <ResizablePane storageKey="wiki-comments" side="right" defaultWidth={360} minWidth={260} maxWidth={560} aria-label={t('wiki.comments')} className="hidden border-l border-border md:flex print:hidden">
      <div className="flex min-h-toolbar items-center gap-2 border-b border-border px-4">
        <h2 className="flex-1 text-base font-semibold">{t('wiki.comments')}</h2>
        <IconButton small icon={XIcon} label={t('wiki.close')} onClick={onClose} />
      </div>
      <div className="scroll-thin grid content-start gap-3 overflow-y-auto p-4">
        {canComment ? <Composer key={draft ? draft.quote : 'page'} pageId={pageId} parentId={null} anchor={draft} placeholder={draft ? t('wiki.comments.inline') : t('wiki.comments.add')} onDone={onDraftDone} /> : null}
        {open.length === 0 && !draft ? <Empty icon={MessageSquareIcon} title={t('wiki.comments.empty')} body={t('wiki.comments.empty.body')} /> : null}
        {open.map((root) => thread(root, active === root.id))}
        {done.length > 0 ? (
          <Button variant="text" compact align="start" onClick={() => setShowDone(!showDone)}>
            {t('wiki.comments.resolved', { n: done.length })}
          </Button>
        ) : null}
        {showDone ? done.map((root) => thread(root, false)) : null}
      </div>
    </ResizablePane>
  )
}

function Quote({ text }: { text: string }) {
  return <p className="truncate border-l-2 border-signal-amber pl-2 text-xs text-muted-foreground">{text}</p>
}

function Thread({ root, replies, canComment, admin, selected, onSelect }: { root: WikiComment; replies: readonly WikiComment[]; canComment: boolean; admin: boolean; selected: boolean; onSelect: () => void }) {
  const t = useT()
  const anchor = readAnchor(root.anchor)
  const resolved = root.resolvedAt !== null
  return (
    <Frame tone={selected ? 'selected' : 'surface'} onClick={onSelect} className={cn('grid gap-2 rounded-lg bg-background p-3', resolved && 'opacity-70')}>
      {anchor ? <Quote text={anchor.quote} /> : null}
      <Entry comment={root} admin={admin} />
      {replies.map((reply) => (
        <Entry key={reply.id} comment={reply} admin={admin} />
      ))}
      {canComment ? (
        <div>
          <Button variant="text" compact onClick={() => send('put', `/wiki/comments/${root.id}`, { body: null, resolved: !resolved })}>
            {resolved ? t('wiki.comments.reopen') : t('wiki.comments.resolve')}
          </Button>
        </div>
      ) : null}
      {canComment && !resolved ? <Composer pageId={0} parentId={root.id} anchor={null} placeholder={t('wiki.comments.reply')} onDone={() => undefined} /> : null}
    </Frame>
  )
}

function Entry({ comment, admin }: { comment: WikiComment; admin: boolean }) {
  const t = useT()
  const format = useFormat()
  const { props } = usePage()
  const mine = comment.author !== null && comment.author.id === props.me?.id
  return (
    <div className="flex gap-2">
      <Avatar name={comment.author?.name ?? '?'} id={comment.author?.id ?? 0} size={24} />
      <div className="min-w-0 flex-1">
        <p className="text-sm font-medium">
          {comment.author?.name ?? t('wiki.person.removed')} <span className="text-xs font-normal text-muted-foreground">{format.modified(comment.createdAt)}</span>
        </p>
        <p className="text-sm whitespace-pre-wrap [overflow-wrap:anywhere]">{comment.body}</p>
      </div>
      {mine || admin ? <IconButton small icon={Trash2Icon} label={t('wiki.comments.delete')} onClick={() => send('delete', `/wiki/comments/${comment.id}`)} /> : null}
    </div>
  )
}

function Composer({ pageId, parentId, anchor, placeholder, onDone }: { pageId: number; parentId: number | null; anchor: Anchor | null; placeholder: string; onDone: () => void }) {
  const t = useT()
  const [body, setBody] = useState('')
  const { props } = usePage<{ page?: { id: number } }>()
  const target = pageId || props.page?.id || 0
  const post = () => {
    if (!body.trim()) return
    send('post', `/wiki/pages/${target}/comments`, { parentId, body: body.trim(), anchor }, { onSuccess: () => {
      setBody('')
      onDone()
    } })
  }
  return (
    <div className="grid gap-2">
      {anchor ? <Quote text={anchor.quote} /> : null}
      <InlineInput label={placeholder} placeholder={placeholder} value={body} onChange={(event) => setBody(event.target.value)} multiline height={parentId === null ? 72 : 48} width="100%" />
      {parentId === null ? <p className="text-xs text-muted-foreground">{t('wiki.comments.hint')}</p> : null}
      <div className="flex justify-end gap-2">
        {anchor ? (
          <Button variant="text" compact onClick={onDone}>
            {t('wiki.cancel')}
          </Button>
        ) : null}
        <Button variant="filled" compact disabled={!body.trim()} onClick={post}>
          {t('wiki.comments.post')}
        </Button>
      </div>
    </div>
  )
}
