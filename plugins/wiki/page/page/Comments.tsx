import { Avatar, Button, Empty, IconButton, RichText, Row, Section, Select, SidePanel, Spacer, Stack, Text, ToggleChip, useState, useT, type Doc } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { passages, plain } from '../shared/doc.ts'
import { fill, when } from '../shared/format.ts'
import { useMentions } from '../shared/people.ts'
import { type PageInfo, type Remark } from '../shared/types.ts'
import { Reader } from './Reader.tsx'

type Panel = { page: PageInfo; doc: Doc | null; comments: Remark[]; canComment: boolean; act: Act; onClose: () => void }
type WriterProps = { label: string; action: string; value?: Doc; busy: boolean; onSend: (body: Doc) => Promise<boolean>; onCancel?: () => void }

function Writer({ label, action, value, busy, onSend, onCancel }: WriterProps) {
  const t = useT()
  const mentions = useMentions()
  const [body, setBody] = useState<Doc | null>(value ?? null)
  const [round, setRound] = useState(0)
  const send = async () => {
    if (body === null || !(await onSend(body))) return
    setBody(null)
    setRound(round + 1)
  }
  return (
    <Stack gap={2}>
      <RichText key={round} label={label} value={body} placeholder={label} found={mentions.found} onChange={setBody} onSearch={mentions.onSearch} />
      <Row gap={2}>
        <Button variant="filled" disabled={busy || body === null || plain(body).trim() === ''} onPress={() => void send()}>
          {action}
        </Button>
        {onCancel ? <Button onPress={onCancel}>{t('cancel')}</Button> : null}
      </Row>
    </Stack>
  )
}

function One({ remark, page, act, canComment }: { remark: Remark; page: PageInfo; act: Act; canComment: boolean }) {
  const t = useT()
  const [mode, setMode] = useState<'read' | 'edit' | 'delete'>('read')
  const path = `/comments/${remark.id}`
  const save = async (body: Doc) => {
    const done = await act.run('put', path, { body })
    if (done) setMode('read')
    return done
  }
  return (
    <Stack gap={1}>
      <Row gap={2}>
        <Avatar name={remark.author.name} showName />
        <Text tone="muted" size="small">
          {`${when(t, remark.created_at)}${remark.edited ? ` · ${t('comments.edited')}` : ''}`}
        </Text>
        <Spacer />
        {remark.mine && canComment ? <IconButton icon="edit" label={t('comments.edit')} onPress={() => setMode('edit')} /> : null}
        {(remark.mine && canComment) || page.role === 'admin' ? <IconButton icon="trash" label={t('comments.delete')} onPress={() => setMode('delete')} /> : null}
      </Row>
      {mode === 'edit' ? <Writer label={t('comments.edit')} action={t('save')} value={remark.body} busy={act.busy} onSend={save} onCancel={() => setMode('read')} /> : <Reader label={t('comments')} doc={remark.body} />}
      {mode === 'delete' ? <Confirm question={t('comments.sure')} action={t('comments.delete')} busy={act.busy} onConfirm={() => void act.run('delete', path, undefined, t('comments.deleted'))} onCancel={() => setMode('read')} /> : null}
    </Stack>
  )
}

function Thread({ first, replies, page, act, canComment }: { first: Remark; replies: Remark[]; page: PageInfo; act: Act; canComment: boolean }) {
  const t = useT()
  const [answering, setAnswering] = useState(false)
  const resolved = first.resolved_at !== null
  const reply = async (body: Doc) => {
    const done = await act.run('post', `/pages/${page.id}/comments`, { body, parent: first.id })
    if (done) setAnswering(false)
    return done
  }
  return (
    <Stack gap={2}>
      {first.quote === null ? null : <Text tone="muted">{`“${first.quote}”`}</Text>}
      <One remark={first} page={page} act={act} canComment={canComment} />
      {resolved ? <Text tone="subtle" size="small">{fill(t('comments.resolvedBy'), { name: first.resolved_by ?? '' })}</Text> : null}
      {replies.length > 0 ? (
        <Section title={fill(t(replies.length === 1 ? 'comments.reply.one' : 'comments.replies'), { n: replies.length })}>
          {replies.map((remark) => (
            <One key={remark.id} remark={remark} page={page} act={act} canComment={canComment} />
          ))}
        </Section>
      ) : null}
      {answering ? <Writer label={t('comments.reply')} action={t('comments.post')} busy={act.busy} onSend={reply} onCancel={() => setAnswering(false)} /> : null}
      {canComment && !answering ? (
        <Row gap={2}>
          <Button variant="text" onPress={() => setAnswering(true)}>
            {t('comments.reply')}
          </Button>
          <Button variant="text" onPress={() => void act.run('put', `/comments/${first.id}/resolved`, { on: !resolved })}>
            {t(resolved ? 'comments.reopen' : 'comments.resolve')}
          </Button>
        </Row>
      ) : null}
    </Stack>
  )
}

export function Comments({ page, doc, comments, canComment, act, onClose }: Panel) {
  const t = useT()
  const [showResolved, setShowResolved] = useState(false)
  const [quote, setQuote] = useState('')
  const threads = comments.filter((one) => one.parent === null)
  const done = threads.filter((one) => one.resolved_at !== null)
  const shown = showResolved ? done : threads.filter((one) => one.resolved_at === null)
  const lines = passages(doc)
  const post = async (body: Doc) => {
    const sent = await act.run('post', `/pages/${page.id}/comments`, { body, quote: quote === '' ? null : quote })
    if (sent) setQuote('')
    return sent
  }
  return (
    <SidePanel label={t('comments')} onClose={onClose}>
      <Row gap={2}>
        <Text size="large">{t('comments')}</Text>
        {done.length > 0 ? <ToggleChip label={fill(t('comments.resolved'), { n: done.length })} pressed={showResolved} onChange={setShowResolved} /> : null}
      </Row>
      {canComment ? (
        <Stack gap={2}>
          {lines.length > 0 ? <Select label={t('comments.about')} search value={quote} onChange={setQuote} options={[{ value: '', label: t('comments.about.page') }, ...lines.map((line) => ({ value: line, label: line }))]} /> : null}
          <Writer label={t('comments.add')} action={t('comments.post')} busy={act.busy} onSend={post} />
        </Stack>
      ) : null}
      {shown.length === 0 ? <Empty title={t('comments.empty')} body={canComment ? t('comments.empty.body') : undefined} /> : null}
      <Stack gap={4}>
        {shown.map((first) => (
          <Thread key={first.id} first={first} replies={comments.filter((one) => one.parent === first.id)} page={page} act={act} canComment={canComment} />
        ))}
      </Stack>
    </SidePanel>
  )
}
