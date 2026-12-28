import { Button, List, ListItem, Text, useState, useT } from '@a-cloud/ui'
import { BookCard, BookDialog } from '../parts/BookCard.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import type { FrameData } from '../shared/types.ts'

type AddressBooksData = { frame: FrameData }

export function AddressBooks({ frame }: AddressBooksData) {
  const t = useT()
  const act = useAct()
  const [creating, create] = useState(false)
  const own = frame.books.filter((book) => book.role === 'owner')
  return (
    <Frame title={t('nav.books')} frame={frame} at="books" act={act} here="/books" actions={<Button onPress={() => create(true)}>{t('book.new')}</Button>} readable>
      <Text tone="muted">{t('books.devices')}</Text>
      {creating ? <BookDialog onDone={() => create(false)} /> : null}
      {frame.books.map((book) => (
        <BookCard key={book.id} book={book} act={act} last={own.length < 2} />
      ))}
      <List label={t('nav.history')}>
        <ListItem title={t('nav.history')} description={t('history.body')} to="/history" />
      </List>
    </Frame>
  )
}
