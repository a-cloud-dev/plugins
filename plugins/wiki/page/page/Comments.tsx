import { Button, Comment, IconButton, Reactions, Row, SidePanel, Stack, Text, ToggleChip, useEffect, useFormat, useState, useT, type Doc } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import type { PageInfo, Passage, Remark } from '../shared/types.ts'
import { Reader } from './Reader.tsx'
import { useNotes, Write, type Notes } from './Write.tsx'

type Panel = { page: PageInfo; thread: number | null; about: Passage | null; onAbout: (about: Passage | null) => void; comments: Remark[]; cut: boolean; canComment: boolean; linked: boolean; writing: boolean; act: Act; onClose: () => void }
type Talk = { page: PageInfo; act: Act; canComment: boolean; notes: Notes }

const place = (page: PageInfo, what: string): string => `${page.me.id}:${page.id}:${what}`

function One({ remark, page, act, canComment, notes, current = false, children }: Talk & { remark: Remark; current?: boolean; children?: Parameters<typeof Comment>[0]['children'] }) {
  const t = useT()
  const path = `/comments/${remark.id}`
  const mine = remark.mine && canComment
  const resolved = remark.resolved_at !== null
  const edit = place(page, `edit:${remark.id}`)
  const isEdited = mine && notes.holds(edit)
  const remove = async () => {
    if (await act.run('delete', path)) act.offer(t('comments.deleted'), () => act.run('post', `${path}/back`))
  }
  const actions = [
    ...(canComment && remark.parent === null ? [{ id: 'resolve', icon: 'check' as const, label: t(resolved ? 'comments.reopen' : 'comments.resolve'), pressed: resolved }] : []),
    ...(mine ? [{ id: 'edit', icon: 'edit' as const, label: t('comments.edit') }] : []),
    ...(mine || page.role === 'admin' ? [{ id: 'delete', icon: 'trash' as const, label: t('comments.delete'), danger: true }] : []),
  ]
  const choose = (action: string) => {
    if (action === 'resolve') void act.run('put', `${path}/resolved`, { on: !resolved })
    else if (action === 'edit') notes.open(edit)
    else void remove()
  }
  return (
    <Comment
      author={(remark.origin === null ? remark.author.name : remark.origin) || t('comments.someone')}
      at={remark.created_at}
      edited={remark.edited}
      marks={remark.origin === null ? undefined : [{ kind: 'tag', label: t('comments.imported') }]}
      quote={remark.quote ?? undefined}
      current={current}
      actions={actions}
      onAction={choose}
    >
      {isEdited ? <Write id={edit} label={t('comments.edit')} send={t('save')} notes={notes} value={remark.body} onSend={(body) => act.run('put', path, { body })} /> : <Reader label={t('comments')} doc={remark.body} />}
      {children}
    </Comment>
  )
}

function Thread({ first, replies, current, ...talk }: Talk & { first: Remark; replies: Remark[]; current: boolean }) {
  const { page, act, canComment, notes } = talk
  const t = useT()
  const { fill } = useFormat()
  const resolved = first.resolved_at !== null
  const reply = canComment && !resolved ? place(page, `reply:${first.id}`) : null
  const foot = (remark: Remark) => (
    <Row gap={1} wrap>
      {reply === null ? null : (
        <Button variant="quiet" onPress={() => notes.open(reply)}>
          {t('comments.reply')}
        </Button>
      )}
      <Reactions given={remark.reactions} onReact={(reaction) => void act.run('put', `/comments/${remark.id}/reaction`, reaction)} />
    </Row>
  )
  return (
    <Stack gap={2}>
      <One remark={first} current={current} {...talk}>
        {foot(first)}
        {resolved ? <Text tone="subtle" size="small">{first.resolved_by === null ? t('comments.done') : fill('comments.resolvedBy', { name: first.resolved_by })}</Text> : null}
        {replies.map((remark) => (
          <One key={remark.id} remark={remark} {...talk}>
            {foot(remark)}
          </One>
        ))}
      </One>
      {reply !== null && notes.holds(reply) ? <Write id={reply} label={t('comments.reply')} send={t('comments.send')} notes={notes} onSend={(body) => act.run('post', `/pages/${page.id}/comments`, { body, parent: first.id })} /> : null}
    </Stack>
  )
}

export function Comments({ page, thread, about, onAbout, comments, cut, canComment, linked, writing, act, onClose }: Panel) {
  const t = useT()
  const { fill } = useFormat()
  const [showResolved, setShowResolved] = useState(false)
  const notes = useNotes()
  const fresh = place(page, 'new')
  const passage = about ?? notes.find(fresh)?.about ?? null
  useEffect(() => {
    if (writing || about !== null) notes.open(fresh)
  }, [writing, about])
  const talk = { page, act, canComment, notes }
  const threads = comments.filter((one) => one.parent === null)
  const done = threads.filter((one) => one.resolved_at !== null)
  const listed = (showResolved ? done : threads.filter((one) => one.resolved_at === null)).toReversed()
  const shown = [...listed.filter((one) => one.id === thread), ...listed.filter((one) => one.id !== thread)]
  const post = async (body: Doc) => {
    const sent = await act.run('post', `/pages/${page.id}/comments`, { body, quote: passage?.quote ?? null, block: passage?.block ?? null })
    if (sent) onAbout(null)
    return sent
  }
  const leaveOut = () => {
    const note = notes.find(fresh)
    if (note) notes.put({ ...note, about: null })
    onAbout(null)
  }
  return (
    <SidePanel label={t('comments')} linked={linked} onClose={onClose}>
      {done.length > 0 ? (
        <Row>
          <ToggleChip label={fill('comments.resolved', { n: done.length })} pressed={showResolved} onChange={setShowResolved} />
        </Row>
      ) : null}
      {canComment ? (
        <Stack gap={2}>
          {passage === null ? null : (
            <Row gap={2}>
              <Text tone="muted">{fill('quoted', { text: passage.quote })}</Text>
              <IconButton icon="close" label={t('comments.about.drop')} onPress={leaveOut} />
            </Row>
          )}
          <Write id={fresh} label={t('comments.add')} send={t('comments.send')} notes={notes} about={passage} onSend={post} onCancel={() => onAbout(null)} />
        </Stack>
      ) : null}
      {shown.length === 0 ? <Text tone="muted">{t('comments.empty')}</Text> : null}
      <Stack gap={6}>
        {shown.map((first) => (
          <Thread key={first.id} first={first} current={first.id === thread} replies={comments.filter((one) => one.parent === first.id)} {...talk} />
        ))}
      </Stack>
      {cut ? <Text tone="muted">{t('comments.cut')}</Text> : null}
    </SidePanel>
  )
}
