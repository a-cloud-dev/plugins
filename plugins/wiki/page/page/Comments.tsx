import { Avatar, IconButton, RichText, Row, SidePanel, Spacer, Stack, Text, ToggleChip, useState, useT, type Doc } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { fill, when } from '../shared/format.ts'
import { useMentions, withMentions, withoutMentions } from '../shared/people.ts'
import type { PageInfo, Passage, Remark } from '../shared/types.ts'
import { Reactions } from './Reactions.tsx'
import { Reader } from './Reader.tsx'

type Panel = { page: PageInfo; thread: number | null; about: Passage | null; onAbout: (about: Passage | null) => void; comments: Remark[]; cut: boolean; canComment: boolean; linked: boolean; writing: boolean; act: Act; onClose: () => void }
type NoteProps = { label: string; value?: Doc; me?: string; autoFocus?: boolean; onSend: (body: Doc) => Promise<boolean> }

function Note({ label, value, me, autoFocus, onSend }: NoteProps) {
  const { found, known, onSearch } = useMentions()
  const [round, setRound] = useState(0)
  const send = async (body: Doc | null) => {
    if (body !== null && (await onSend(withMentions(body, known)))) setRound(round + 1)
  }
  const field = <RichText key={round} label={label} value={value ? withoutMentions(value, known) : null} placeholder={label} autoFocus={autoFocus} found={found} onSave={(body) => void send(body)} onSearch={onSearch} />
  if (me === undefined) return field
  return (
    <Row gap={2} align="start">
      <Avatar name={me} />
      <Stack>{field}</Stack>
    </Row>
  )
}

function One({ remark, page, act, canComment }: { remark: Remark; page: PageInfo; act: Act; canComment: boolean }) {
  const t = useT()
  const [asking, setAsking] = useState(false)
  const path = `/comments/${remark.id}`
  const mine = remark.mine && canComment
  const resolved = remark.resolved_at !== null
  return (
    <Stack gap={1}>
      <Row gap={2}>
        <Avatar name={remark.origin === null ? remark.author.name : remark.origin || t('comments.someone')} showName />
        <Text tone="muted" size="small">
          {`${when(t, remark.created_at)}${remark.edited ? ` · ${t('comments.edited')}` : ''}${remark.origin === null ? '' : ` · ${t('comments.imported')}`}`}
        </Text>
        <Spacer />
        {canComment && remark.parent === null ? <IconButton icon="check" pressed={resolved} label={t(resolved ? 'comments.reopen' : 'comments.resolve')} onPress={() => void act.run('put', `${path}/resolved`, { on: !resolved })} /> : null}
        {mine || page.role === 'admin' ? <IconButton icon="trash" label={t('comments.delete')} onPress={() => setAsking(true)} /> : null}
      </Row>
      {mine ? <Note label={t('comments.edit')} value={remark.body} onSend={(body) => act.run('put', path, { body })} /> : <Reader label={t('comments')} doc={remark.body} />}
      <Row gap={1} wrap>
        <Reactions path={path} reactions={remark.reactions} act={act} />
      </Row>
      {asking ? <Confirm question={t('comments.sure')} action={t('comments.delete')} busy={act.busy} onConfirm={() => void act.run('delete', path)} onCancel={() => setAsking(false)} /> : null}
    </Stack>
  )
}

function Thread({ first, replies, page, act, canComment }: { first: Remark; replies: Remark[]; page: PageInfo; act: Act; canComment: boolean }) {
  const t = useT()
  const resolved = first.resolved_at !== null
  return (
    <Stack gap={2}>
      {first.quote === null ? null : <Text tone="muted">{`“${first.quote}”`}</Text>}
      {[first, ...replies].map((remark) => (
        <One key={remark.id} remark={remark} page={page} act={act} canComment={canComment} />
      ))}
      {resolved ? <Text tone="subtle" size="small">{first.resolved_by === null ? t('comments.done') : fill(t('comments.resolvedBy'), { name: first.resolved_by })}</Text> : null}
      {canComment && !resolved ? <Note label={t('comments.reply')} me={page.me} onSend={(body) => act.run('post', `/pages/${page.id}/comments`, { body, parent: first.id })} /> : null}
    </Stack>
  )
}

export function Comments({ page, thread, about, onAbout, comments, cut, canComment, linked, writing, act, onClose }: Panel) {
  const t = useT()
  const [showResolved, setShowResolved] = useState(false)
  const threads = comments.filter((one) => one.parent === null)
  const done = threads.filter((one) => one.resolved_at !== null)
  const listed = (showResolved ? done : threads.filter((one) => one.resolved_at === null)).toReversed()
  const shown = [...listed.filter((one) => one.id === thread), ...listed.filter((one) => one.id !== thread)]
  const post = async (body: Doc) => {
    const sent = await act.run('post', `/pages/${page.id}/comments`, { body, quote: about?.quote ?? null, block: about?.block ?? null })
    if (sent) onAbout(null)
    return sent
  }
  return (
    <SidePanel label={t('comments')} linked={linked} onClose={onClose}>
      {done.length > 0 ? (
        <Row>
          <ToggleChip label={fill(t('comments.resolved'), { n: done.length })} pressed={showResolved} onChange={setShowResolved} />
        </Row>
      ) : null}
      {canComment ? (
        <Stack gap={2}>
          {about === null ? null : (
            <Row gap={2}>
              <Text tone="muted">{`“${about.quote}”`}</Text>
              <IconButton icon="close" label={t('comments.about.drop')} onPress={() => onAbout(null)} />
            </Row>
          )}
          <Note key={about?.quote ?? ''} label={t('comments.add')} me={page.me} autoFocus={writing || about !== null} onSend={post} />
        </Stack>
      ) : null}
      {shown.length === 0 ? <Text tone="muted">{t('comments.empty')}</Text> : null}
      <Stack gap={6}>
        {shown.map((first) => (
          <Thread key={first.id} first={first} replies={comments.filter((one) => one.parent === first.id)} page={page} act={act} canComment={canComment} />
        ))}
      </Stack>
      {cut ? <Text tone="muted">{t('comments.cut')}</Text> : null}
    </SidePanel>
  )
}
