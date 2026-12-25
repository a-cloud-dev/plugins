import { memo, useRef, useState, type MouseEvent, type RefObject } from 'react'
import { shortOf } from '../../page/shared/clock.ts'
import type { RailRow } from '../../page/shared/rail.ts'
import { useLink, useRun } from './context.ts'
import { Heap, RoomFace } from './Face.tsx'
import { Icon, Tool } from './icons.tsx'
import type { Link } from './link.ts'
import { Choices, type Choice } from './Popup.tsx'
import { useHold } from './useHold.ts'

function RowMenu({ row, name, anchor, onClose }: { row: RailRow; name: string; anchor: RefObject<HTMLElement | null>; onClose: () => void }) {
  const { t, rail, data, tell } = useLink()
  const run = useRun()
  const at = `/c/${row.id}`
  const items: Choice[] = [
    { id: 'pin', label: t(row.starred ? 'star.undo' : 'star.do') },
    { id: 'read', label: t(row.unread > 0 ? 'unreads.read' : 'unread.do') },
    ...(rail.area === 'chat' ? rail.shelves.filter((shelf) => shelf.id !== row.shelf).map((shelf, index) => ({ id: `into:${shelf.id}`, label: `${t('shelf.into')} ${shelf.name}`, apart: index === 0 })) : []),
    ...(rail.area === 'chat' ? [{ id: 'fresh', label: t('shelf.intoNew'), apart: rail.shelves.every((shelf) => shelf.id === row.shelf) }] : []),
    ...(row.shelf === null ? [] : [{ id: 'out', label: t('shelf.out') }]),
    ...(row.invited ? [] : [{ id: 'hide', label: t(row.hidden ? 'channel.show' : 'chat.hide'), apart: true }]),
  ]
  const hide = () => {
    if (row.hidden) return void run(`${at}/place`, { hidden: false })
    const isChat = rail.area === 'chat'
    void run(`${at}/place`, { hidden: true }, isChat ? 'chat.hidden' : 'channel.hidden').then((ok) => (ok && data.room === row.id ? tell('go', isChat ? '/' : '/teams') : undefined))
  }
  const choose = (id: string) => {
    if (id === 'pin') void run(`${at}/place`, { starred: !row.starred })
    else if (id === 'hide') hide()
    else if (id === 'fresh') tell('shelfWith', row.id)
    else if (id === 'read') void run(`${at}/${row.unread > 0 ? 'seen' : 'unread'}`, {})
    else void run(`${at}/place`, { shelf: id === 'out' ? null : Number(id.slice(5)), moved: true })
  }
  return <Choices anchor={anchor} label={name} items={items} onChoose={choose} onClose={onClose} />
}

type Props = { row: RailRow; current: boolean; onOpen: (room: string) => void; t: Link['t']; locale: string }

const isSame = (one: Props, other: Props): boolean => one.current === other.current && one.t === other.t && one.locale === other.locale && one.onOpen === other.onOpen && JSON.stringify(one.row) === JSON.stringify(other.row)

export const Row = memo(function Row({ row, current, onOpen, t, locale }: Props) {
  const [isOpen, setOpen] = useState(false)
  const place = useRef<HTMLLIElement>(null)
  const isNew = row.unread > 0 || row.invited
  const name = row.name.trim() || t('room.nameless')
  const isChannel = row.kind === 'channel'
  const state = row.presence === undefined ? '' : t(`presence.${row.presence}`)
  const hold = useHold(() => setOpen(true))
  const onContextMenu = (event: MouseEvent) => {
    event.preventDefault()
    setOpen(true)
  }
  return (
    <li ref={place} className={`${isNew ? 'new' : ''}${isChannel ? ' flat' : ''}`} onContextMenu={onContextMenu}>
      <button type="button" className="conv" {...hold} aria-current={current ? 'page' : undefined} onClick={() => onOpen(row.id)}>
        {isChannel ? null : row.mates && row.mates.length > 1 ? <Heap names={row.mates} /> : <RoomFace name={name} kind={row.kind} presence={row.presence} />}
        <span className="named">{name}{state === '' ? null : <span className="spoken">{`, ${state}`}</span>}{isChannel && row.locked ? <Icon name="lock" /> : null}</span>
        {row.at && !isChannel ? <time dateTime={row.at}>{shortOf(row.at, locale)}</time> : null}
        {isChannel ? null : <span className="last">{row.invited ? t('nav.invited') : row.draft ? `${t('rail.draft')} ` : ''}{row.invited ? '' : row.words || (row.at === null ? t('feed.empty') : '')}</span>}
        {row.level === '' ? null : <span className="weight" role="img" aria-label={t(`level.${row.level}`)}><Icon name="important" /></span>}
        {row.unread > 0 || row.invited ? <span className={row.loud ? 'dot loud' : 'dot'} role="img" aria-label={t('rail.unread').replace('{count}', String(row.unread))}>{row.loud ? '@' : ''}</span> : null}
      </button>
      <span className="act"><Tool icon="more" label={`${t('more')}: ${name}`} expanded={isOpen} tabbable={false} onPress={() => setOpen(!isOpen)} /></span>
      {isOpen ? <RowMenu row={row} name={name} anchor={place} onClose={() => setOpen(false)} /> : null}
    </li>
  )
}, isSame)
