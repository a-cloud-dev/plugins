import { List, Stack, type ListItem, type Page } from '@a-cloud/ui'

export type RowElement = Extract<ReturnType<typeof ListItem>, { key: unknown }>
export type Question = Parameters<typeof Page>[0]['children']
type Props = { rows: RowElement[]; at: string | null; question: Question; empty?: string }

export function AskList({ rows, at, question, empty }: Props) {
  const place = rows.findIndex((row) => row.key === at) + 1
  if (place === 0) return <List empty={empty}>{rows}</List>
  return (
    <Stack gap={3}>
      <List>{rows.slice(0, place)}</List>
      {question}
      {place < rows.length ? <List>{rows.slice(place)}</List> : null}
    </Stack>
  )
}
