import { Button, ColourField, Form, IconButton, Menu, Row, Section, Select, Stack, Text, TextField, useForm, useState, useT } from '@a-cloud/ui'
import { formError, type Act } from '../shared/act.ts'
import { asHex, colours, hexOf, signalOf } from '../shared/colours.ts'
import { fill, many, short, type Texts } from '../shared/format.ts'
import { canManage, type Book, type Share } from '../shared/types.ts'
import { PeoplePicker } from './PeoplePicker.tsx'

const partyName = (t: Texts, share: Share): string => (share.kind === 'everyone' || share.kind === 'unknown' ? t(`party.${share.kind}`) : share.name)

const ROLES = ['view', 'edit', 'manage']

export function BookForm({ book, onDone }: { book?: Book; onDone: () => void }) {
  const t = useT()
  const form = useForm({ name: book?.name ?? '', description: book?.description ?? '', colour: asHex(book?.colour ?? '') })
  const send = () => (book ? form.put(`/books/${book.id}`, { onSuccess: onDone }) : form.post('/books', { onSuccess: onDone }))
  return (
    <Form label={t(book ? 'book.change' : 'book.new')} error={formError(t, form.errors)} onSubmit={send}>
      <TextField label={t('book.name')} autoFocus required maxLength={100} {...form.field('name')} />
      <TextField label={t('book.description')} maxLength={500} {...form.field('description')} />
      <ColourField label={t('book.colour')} value={signalOf(form.data.colour)} options={colours(t)} onChange={(colour) => form.setData({ colour: hexOf(colour) })} />
      <Row gap={2}>
        <Button onPress={onDone}>{t('cancel')}</Button>
        <Button type="submit" variant="filled" disabled={form.processing}>
          {t('save')}
        </Button>
      </Row>
    </Form>
  )
}

function Sharing({ book, act }: { book: Book; act: Act }) {
  const t = useT()
  const roles = ROLES.map((role) => ({ value: role, label: t(`role.${role}`) }))
  const grant = (kind: string, party: string, role: string) => void act.run('post', `/books/${book.id}/shares`, { kind, party, role })
  return (
    <Stack gap={2}>
      <PeoplePicker act={act} without={book.shares.map((share) => `${share.kind}:${share.party}`)} onPick={({ kind, id }) => grant(kind, id, 'view')} />
      {book.shares.map((share) => (
        <Row key={share.id} gap={2} align="between">
          <Text>{partyName(t, share)}</Text>
          <Row gap={2}>
            {share.kind === 'unknown' || share.role === 'unknown' ? (
              <Text tone="muted">{t(`role.${share.role}`)}</Text>
            ) : (
              <Select compact label={fill(t('share.role'), { name: partyName(t, share) })} value={share.role} options={roles} onChange={(role) => grant(share.kind, share.party, role)} />
            )}
            <IconButton icon="close" label={fill(t('share.end'), { name: partyName(t, share) })} onPress={() => void act.run('delete', `/books/${book.id}/shares/${share.id}`)} />
          </Row>
        </Row>
      ))}
      <Text tone="muted" size="small">
        {t('share.private')}
      </Text>
    </Stack>
  )
}

function Delete({ book, act, onCancel }: { book: Book; act: Act; onCancel: () => void }) {
  const t = useT()
  const [name, setName] = useState('')
  const run = () => void act.run('delete', `/books/${book.id}`, { name }).then((done) => (done ? onCancel() : undefined))
  return (
    <Form label={t('book.delete')} onSubmit={run}>
      <Text>{many(t, 'book.delete.sure', book.count, { name: book.name })}</Text>
      <TextField label={t('book.delete.name')} autoFocus value={name} onChange={setName} />
      <Row gap={2}>
        <Button onPress={onCancel}>{t('cancel')}</Button>
        <Button type="submit" variant="danger" disabled={act.busy || name !== book.name}>
          {t('book.delete')}
        </Button>
      </Row>
    </Form>
  )
}

export function BookCard({ book, act, last }: { book: Book; act: Act; last: boolean }) {
  const t = useT()
  const [opened, open] = useState<'share' | 'change' | 'delete' | null>(null)
  const own = book.role === 'owner'
  const hint = own ? many(t, 'book.count', book.count) : many(t, 'book.from', book.count, { owner: book.owner, role: t(`role.${book.role}`) })
  const items = [
    ...(canManage(book) ? [{ id: 'change', label: t('book.change'), icon: 'edit' as const }] : []),
    ...(own && !last ? [{ id: 'delete', label: t('book.delete'), icon: 'trash' as const, danger: true, separator: true }] : []),
    ...(own ? [] : [{ id: 'leave', label: t('book.leave'), icon: 'close' as const }]),
  ]
  const choose = (item: string) => {
    if (item === 'leave') return void act.run('post', `/books/${book.id}/leave`)
    open(item === 'change' ? 'change' : 'delete')
  }
  const people = book.shares.map((share) => partyName(t, share)).join(', ')
  return (
    <Section title={book.name} hint={short([hint, book.description].filter((part) => part !== '').join(' · '), 500)}>
      {people === '' || opened === 'share' ? null : <Text tone="muted">{fill(t('share.with'), { people: people.slice(0, 400) })}</Text>}
      <Row gap={2}>
        {canManage(book) ? <Button onPress={() => open(opened === 'share' ? null : 'share')}>{t('share')}</Button> : null}
        {items.length > 0 ? <Menu label={fill(t('book.more'), { name: book.name })} icon="more" items={items} onChoose={choose} /> : null}
      </Row>
      {opened === 'share' ? <Sharing book={book} act={act} /> : null}
      {opened === 'change' ? <BookForm book={book} onDone={() => open(null)} /> : null}
      {opened === 'delete' ? <Delete book={book} act={act} onCancel={() => open(null)} /> : null}
    </Section>
  )
}
