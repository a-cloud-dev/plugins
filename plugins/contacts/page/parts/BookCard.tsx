import { Access, Button, ColourField, Dialog, Form, Menu, Row, Section, Stack, Text, TextField, useForm, useFound, useState, useT } from '@a-cloud/ui'
import { Confirm } from '../shared/Confirm.tsx'
import { formError, type Act } from '../shared/act.ts'
import { asHex, colours, hexOf, signalOf } from '../shared/colours.ts'
import { fill, many, short, type Texts } from '../shared/format.ts'
import { canManage, type Book, type Share } from '../shared/types.ts'

type Party = { kind: 'user' | 'group'; id: string; name: string }

const partyName = (t: Texts, share: Share): string => (share.kind === 'everyone' || share.kind === 'unknown' ? t(`party.${share.kind}`) : share.name)

const ROLES = ['view', 'edit', 'manage']

export function BookDialog({ book, onDone }: { book?: Book; onDone: () => void }) {
  const t = useT()
  const form = useForm({ name: book?.name ?? '', description: book?.description ?? '', colour: asHex(book?.colour ?? '') })
  const send = () => (book ? form.put(`/books/${book.id}`, { onSuccess: onDone }) : form.post('/books', { onSuccess: onDone }))
  return (
    <Dialog title={t(book ? 'book.change' : 'book.new')} open onClose={onDone}>
      <Form error={formError(t, form.errors)} onSubmit={send}>
        <TextField label={t('book.name')} autoFocus required maxLength={100} {...form.field('name')} />
        <TextField label={t('book.description')} maxLength={500} {...form.field('description')} />
        <ColourField label={t('book.colour')} value={signalOf(form.data.colour)} options={colours(t)} onChange={(colour) => form.setData({ colour: hexOf(colour) })} />
        <Row gap={2} align="end">
          <Button onPress={onDone}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={form.processing}>
            {t('save')}
          </Button>
        </Row>
      </Form>
    </Dialog>
  )
}

const idOf = ({ kind, party }: { kind: string; party: string }): string => `${kind}:${party}`

function Sharing({ book, act, onClose }: { book: Book; act: Act; onClose: () => void }) {
  const t = useT()
  const { found, onSearch } = useFound(async (query: string) => {
    const parties = await act.ask<Party[]>(`/parties?q=${encodeURIComponent(query)}`, [])
    return { query, people: parties.map(({ kind, id, name }) => ({ id: idOf({ kind, party: id }), title: name, ...(kind === 'group' ? { group: true } : {}) })) }
  })
  const entries = book.shares.map((share) => ({
    id: idOf(share),
    title: partyName(t, share),
    ...(share.kind === 'group' || share.kind === 'everyone' ? { group: true } : {}),
    ...(share.kind === 'unknown' || share.role === 'unknown' ? { description: t(`role.${share.role}`) } : { role: share.role }),
  }))
  const grant = ({ id, role = 'view' }: { id: string; role?: string }) => {
    const [kind = '', ...party] = id.split(':')
    void act.run('post', `/books/${book.id}/shares`, { kind, party: party.join(':'), role })
  }
  const end = (id: string) => {
    const share = book.shares.find((one) => idOf(one) === id)
    if (share) void act.run('delete', `/books/${book.id}/shares/${share.id}`)
  }
  return (
    <Dialog title={fill(t('share.title'), { name: book.name })} open onClose={onClose}>
      <Stack gap={3}>
        <Access roles={ROLES.map((role) => ({ value: role, label: t(`role.${role}`) }))} owner={{ id: 'owner', title: book.owner }} entries={entries} found={found} disabled={act.busy} onSearch={onSearch} onAdd={grant} onRole={grant} onRemove={end} />
        <Text tone="muted" size="small">
          {t('share.private')}
        </Text>
      </Stack>
    </Dialog>
  )
}

function Delete({ book, act, onCancel }: { book: Book; act: Act; onCancel: () => void }) {
  const t = useT()
  const [name, setName] = useState('')
  const run = () => void act.run('delete', `/books/${book.id}`, { name }).then((done) => (done ? onCancel() : undefined))
  return (
    <Dialog title={t('book.delete')} open onClose={onCancel}>
      <Form onSubmit={run}>
        <Text>{many(t, 'book.delete.sure', book.count, { name: book.name })}</Text>
        <TextField label={t('book.delete.name')} autoFocus value={name} onChange={setName} />
        <Row gap={2} align="end">
          <Button onPress={onCancel}>{t('cancel')}</Button>
          <Button type="submit" variant="danger" disabled={act.busy || name !== book.name}>
            {t('book.delete')}
          </Button>
        </Row>
      </Form>
    </Dialog>
  )
}

export function BookCard({ book, act, last }: { book: Book; act: Act; last: boolean }) {
  const t = useT()
  const [opened, open] = useState<'share' | 'change' | 'delete' | 'leave' | null>(null)
  const own = book.role === 'owner'
  const hint = own ? many(t, 'book.count', book.count) : many(t, 'book.from', book.count, { owner: book.owner, role: t(`role.${book.role}`) })
  const items = [
    ...(canManage(book) ? [{ id: 'change', label: t('book.change'), icon: 'edit' as const }] : []),
    ...(own && !last ? [{ id: 'delete', label: t('book.delete'), icon: 'trash' as const, danger: true, separator: true }] : []),
  ]
  const choose = (item: string) => open(item === 'change' ? 'change' : 'delete')
  const leave = () => void act.run('post', `/books/${book.id}/leave`).then(() => open(null))
  const people = book.shares.map((share) => partyName(t, share)).join(', ')
  return (
    <Section title={book.name} hint={short([hint, book.description].filter((part) => part !== '').join(' · '), 500)}>
      {people === '' ? null : <Text tone="muted">{fill(t('share.with'), { people: people.slice(0, 400) })}</Text>}
      <Row gap={2}>
        {canManage(book) ? <Button onPress={() => open('share')}>{t('share')}</Button> : null}
        {own ? null : <Button onPress={() => open('leave')}>{t('book.leave')}</Button>}
        {items.length > 0 ? <Menu label={fill(t('book.more'), { name: book.name })} icon="more" items={items} onChoose={choose} /> : null}
      </Row>
      {opened === 'share' ? <Sharing book={book} act={act} onClose={() => open(null)} /> : null}
      {opened === 'change' ? <BookDialog book={book} onDone={() => open(null)} /> : null}
      {opened === 'leave' ? <Confirm question={fill(t('book.leave.sure'), { name: book.name, owner: book.owner })} action={t('book.leave')} busy={act.busy} onCancel={() => open(null)} onConfirm={leave} /> : null}
      {opened === 'delete' ? <Delete book={book} act={act} onCancel={() => open(null)} /> : null}
    </Section>
  )
}
