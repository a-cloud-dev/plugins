import { AppHeader, Button, Section, Text, useState, useT } from '@a-cloud/ui'
import { BookCard, BookForm } from '../parts/BookCard.tsx'
import { Bar } from '../shared/Bar.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import type { FrameData } from '../shared/types.ts'

export type AddressBooksData = { frame: FrameData }

export function AddressBooks({ frame }: AddressBooksData) {
  const t = useT()
  const act = useAct()
  const [creating, create] = useState(false)
  const own = frame.books.filter((book) => book.role === 'owner')
  return (
    <Frame title={t('nav.books')} frame={frame} at="books" act={act} here="/books" readable>
      <AppHeader title={t('nav.books')}>
        <Bar>
          {creating ? null : <Button onPress={() => create(true)}>{t('book.new')}</Button>}
        </Bar>
      </AppHeader>
      {creating ? (
        <Section title={t('book.new')}>
          <BookForm onDone={() => create(false)} />
        </Section>
      ) : null}
      {frame.books.map((book) => (
        <BookCard key={book.id} book={book} act={act} last={own.length < 2} />
      ))}
      <Text tone="muted">{t('books.devices')}</Text>
    </Frame>
  )
}
