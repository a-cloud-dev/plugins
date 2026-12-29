import { Avatar, Button, IconButton, Menu, Reactions, Row, SidePanel, Spacer, Stack, Text, ToggleChip, useEffect, useFormat, useState, useT, type Doc } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import type { PageInfo, Passage, Remark } from '../shared/types.ts'
import { Reader } from './Reader.tsx'
import { useNotes, Write, type Notes } from './Write.tsx'

type Panel = { page: PageInfo; thread: number | null; about: Passage | null; onAbout: (about: Passage | null) => void; comments: Remark[]; cut: boolean; canComment: boolean; linked: boolean; writing: boolean; act: Act; onClose: () => void }
type Talk = { page: PageInfo; act: Act; canComment: boolean; notes: Notes }

const place = (page: PageInfo, what: string): string => `${page.me.id}:${page.id}:${what}`

function Actions({ remark, page, act, onEdit }: Pick<Talk, 'page' | 'act'> & { remark: Remark; onEdit?: () => void }) {
  const t = useT()
  const path = `/comments/${remark.id}`
  const remove = async () => {
    if (await act.run('delete', path)) act.offer(t('comments.deleted'), () => act.run('post', `${path}/back`))
  }
  if (!onEdit && page.role !== 'admin') return null
  return (
    <Menu
      label={t('comments.more')}
      icon="more"
      items={[...(onEdit ? [{ id: 'edit', label: t('comments.edit'), icon: 'edit' as const }] : []), { id: 'delete', label: t('comments.delete'), icon: 'trash' as const, danger: true }]}
      onChoose={(id) => (id === 'edit' ? onEdit?.() : void remove())}
    />
  )
}

function One({ remark, page, act, canComment, notes, onReply }: Talk & { remark: Remark; onReply?: () => void }) {
  const t = useT()
  const { when } = useFormat()
  const path = `/comments/${remark.id}`
  const mine = remark.mine && canComment
  const resolved = remark.resolved_at !== null
  const edit = place(page, `edit:${remark.id}`)
  return (
    <Stack gap={1}>
      <Row gap={2}>
        <Avatar name={remark.origin === null ? remark.author.name : remark.origin || t('comments.someone')} showName />
        <Text tone="muted" size="small">
          {`${when(remark.created_at)}${remark.edited ? ` · ${t('comments.edited')}` : ''}${remark.origin === null ? '' : ` · ${t('comments.imported')}`}`}
        </Text>
        <Spacer />
        {canComment && remark.parent === null ? <IconButton icon="check" pressed={resolved} label={t(resolved ? 'comments.reopen' : 'comments.resolve')} onPress={() => void act.run('put', `${path}/resolved`, { on: !resolved })} /> : null}
        <Actions remark={remark} page={page} act={act} onEdit={mine ? () => notes.open(edit) : undefined} />
      </Row>
      {mine && notes.active === edit ? null : <Reader label={t('comments')} doc={remark.body} />}
      {mine && notes.holds(edit) ? <Write id={edit} label={t('comments.edit')} send={t('save')} notes={notes} value={remark.body} onSend={(body) => act.run('put', path, { body })} /> : null}
      <Row gap={1} wrap>
        {onReply ? (
          <Button variant="quiet" onPress={onReply}>
            {t('comments.reply')}
          </Button>
        ) : null}
        <Reactions given={remark.reactions} onReact={(reaction) => void act.run('put', `${path}/reaction`, reaction)} />
      </Row>
    </Stack>
  )
}

function Thread({ first, replies, ...talk }: Talk & { first: Remark; replies: Remark[] }) {
  const { page, act, canComment, notes } = talk
  const t = useT()
  const { fill } = useFormat()
  const resolved = first.resolved_at !== null
  const reply = canComment && !resolved ? place(page, `reply:${first.id}`) : null
  return (
    <Stack gap={2}>
      {first.quote === null ? null : <Text tone="muted">{fill('quoted', { text: first.quote })}</Text>}
      {[first, ...replies].map((remark) => (
        <One key={remark.id} remark={remark} {...talk} onReply={reply === null ? undefined : () => notes.open(reply)} />
      ))}
      {resolved ? <Text tone="subtle" size="small">{first.resolved_by === null ? t('comments.done') : fill('comments.resolvedBy', { name: first.resolved_by })}</Text> : null}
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
          <Write id={fresh} label={t('comments.add')} send={t('comments.send')} notes={notes} me={page.me.name} about={passage} onSend={post} />
        </Stack>
      ) : null}
      {shown.length === 0 ? <Text tone="muted">{t('comments.empty')}</Text> : null}
      <Stack gap={6}>
        {shown.map((first) => (
          <Thread key={first.id} first={first} replies={comments.filter((one) => one.parent === first.id)} {...talk} />
        ))}
      </Stack>
      {cut ? <Text tone="muted">{t('comments.cut')}</Text> : null}
    </SidePanel>
  )
}
