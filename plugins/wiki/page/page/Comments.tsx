import { Avatar, Button, IconButton, RichText, Row, Select, SidePanel, Spacer, Stack, Text, ToggleChip, useState, useT, type Doc } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { passages } from '../shared/doc.ts'
import { fill, when } from '../shared/format.ts'
import { useMentions, withMentions, withoutMentions } from '../shared/people.ts'
import { type PageInfo, type Remark } from '../shared/types.ts'
import { Reader } from './Reader.tsx'

type Panel = { page: PageInfo; doc: Doc | null; comments: Remark[]; cut: boolean; canComment: boolean; act: Act; onClose: () => void }
type NoteProps = { label: string; value?: Doc; onSend: (body: Doc) => Promise<boolean> }

function Note({ label, value, onSend }: NoteProps) {
  const { found, known, onSearch } = useMentions()
  const [round, setRound] = useState(0)
  const send = async (body: Doc | null) => {
    if (body !== null && (await onSend(withMentions(body, known)))) setRound(round + 1)
  }
  return <RichText key={round} label={label} value={value ? withoutMentions(value, known) : null} placeholder={label} found={found} onSave={(body) => void send(body)} onSearch={onSearch} />
}

function One({ remark, page, act, canComment }: { remark: Remark; page: PageInfo; act: Act; canComment: boolean }) {
  const t = useT()
  const [asking, setAsking] = useState(false)
  const path = `/comments/${remark.id}`
  const mine = remark.mine && canComment
  return (
    <Stack gap={1}>
      <Row gap={2}>
        <Avatar name={remark.author.name} showName />
        <Text tone="muted" size="small">
          {`${when(t, remark.created_at)}${remark.edited ? ` · ${t('comments.edited')}` : ''}`}
        </Text>
        <Spacer />
        {mine || page.role === 'admin' ? <IconButton icon="trash" label={t('comments.delete')} onPress={() => setAsking(true)} /> : null}
      </Row>
      {mine ? <Note label={t('comments.edit')} value={remark.body} onSend={(body) => act.run('put', path, { body })} /> : <Reader label={t('comments')} doc={remark.body} />}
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
      {resolved ? <Text tone="subtle" size="small">{fill(t('comments.resolvedBy'), { name: first.resolved_by ?? '' })}</Text> : null}
      {canComment && !resolved ? <Note label={t('comments.reply')} onSend={(body) => act.run('post', `/pages/${page.id}/comments`, { body, parent: first.id })} /> : null}
      {canComment ? (
        <Row>
          <Button variant="text" onPress={() => void act.run('put', `/comments/${first.id}/resolved`, { on: !resolved })}>
            {t(resolved ? 'comments.reopen' : 'comments.resolve')}
          </Button>
        </Row>
      ) : null}
    </Stack>
  )
}

export function Comments({ page, doc, comments, cut, canComment, act, onClose }: Panel) {
  const t = useT()
  const [showResolved, setShowResolved] = useState(false)
  const [quoting, setQuoting] = useState(false)
  const [quote, setQuote] = useState('')
  const threads = comments.filter((one) => one.parent === null)
  const done = threads.filter((one) => one.resolved_at !== null)
  const shown = showResolved ? done : threads.filter((one) => one.resolved_at === null)
  const lines = passages(doc)
  const post = async (body: Doc) => {
    const sent = await act.run('post', `/pages/${page.id}/comments`, { body, quote: quote === '' ? null : quote })
    if (sent) {
      setQuote('')
      setQuoting(false)
    }
    return sent
  }
  return (
    <SidePanel label={t('comments')} onClose={onClose}>
      <Row gap={2}>
        <Text size="large">{t('comments')}</Text>
        {done.length > 0 ? <ToggleChip label={fill(t('comments.resolved'), { n: done.length })} pressed={showResolved} onChange={setShowResolved} /> : null}
      </Row>
      {shown.length === 0 ? <Text tone="muted">{t('comments.empty')}</Text> : null}
      <Stack gap={6}>
        {shown.map((first) => (
          <Thread key={first.id} first={first} replies={comments.filter((one) => one.parent === first.id)} page={page} act={act} canComment={canComment} />
        ))}
      </Stack>
      {cut ? <Text tone="muted">{t('comments.cut')}</Text> : null}
      {canComment ? (
        <Stack gap={2}>
          <Note label={t('comments.add')} onSend={post} />
          {lines.length > 0 ? (
            <Row>
              <ToggleChip label={t('comments.about')} pressed={quoting} onChange={setQuoting} />
            </Row>
          ) : null}
          {quoting ? <Select label={t('comments.about')} search value={quote} onChange={setQuote} options={[{ value: '', label: t('comments.about.page') }, ...lines.map((line) => ({ value: line, label: line }))]} /> : null}
        </Stack>
      ) : null}
    </SidePanel>
  )
}
