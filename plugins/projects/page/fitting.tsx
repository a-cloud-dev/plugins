import { Avatar as KitAvatar, Board as KitBoard, ListItem as KitListItem, Table as KitTable, useMemo, type ComponentProps } from '@a-cloud/ui'

const MOST = 500
const MOST_IN_MARK = 200
const MOST_NAME = 100
const SAID = new Set(['title', 'description', 'meta', 'text', 'below'])

type Given = Record<string, unknown>

export function short(text: string, most: number): string {
  if (text.length <= most) return text
  return `${text.slice(0, most - 1).replace(/[\uD800-\uDBFF]$/, '')}…`
}

function inMark(mark: Given): Given {
  const limits: Given = { text: MOST_IN_MARK, label: MOST_NAME, name: MOST_NAME }
  return Object.fromEntries(Object.entries(mark).map(([name, value]) => [name, typeof value === 'string' && name in limits ? short(value, Number(limits[name])) : value]))
}

function inside(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(fitted)
  if (typeof value !== 'object' || value === null) return value
  const given = value as Given
  if ('kind' in given) return inMark(given)
  if (given.edit === true && String(given.text).length > MOST) return short(String(given.text), MOST)
  return Object.fromEntries(Object.entries(given).map(([name, held]) => [name, typeof held === 'string' ? (SAID.has(name) ? short(held, MOST) : held) : inside(held)]))
}

const fitted = (value: unknown): unknown => (typeof value === 'string' ? short(value, MOST) : inside(value))

export function Board(props: ComponentProps<'Board'>) {
  const cards = useMemo(() => inside(props.cards) as typeof props.cards, [props.cards])
  return <KitBoard {...props} cards={cards} />
}

export const Table = (props: ComponentProps<'Table'>) => <KitTable {...props} rows={inside(props.rows) as typeof props.rows} />

export const Avatar = (props: ComponentProps<'Avatar'>) => <KitAvatar {...(inMark(props) as typeof props)} />

type ListItemProps = Parameters<typeof KitListItem>[0]

export function ListItem({ below, to, leading, trailing, title, description, meta, ...props }: ListItemProps) {
  const lines = inside({ title, description, meta, leading, trailing }) as Pick<ListItemProps, 'title' | 'description' | 'meta' | 'leading' | 'trailing'>
  return <KitListItem {...props} {...lines} {...(to !== undefined && to.length <= MOST ? { to } : {})} below={below} />
}
