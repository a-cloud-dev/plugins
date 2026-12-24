import { useRef, useState, type KeyboardEvent, type MouseEvent } from 'react'
import { shortOf } from '../../page/shared/clock.ts'
import { pathOf } from '../../page/shared/rooms.ts'
import type { RailGroup, RailRow } from '../../page/shared/rail.ts'
import { useLink, useRun } from './context.ts'
import { Heap, RoomFace, TeamSign } from './Face.tsx'
import { Icon, Tool } from './icons.tsx'
import { ListHead } from './ListHead.tsx'
import { Choices, type Choice } from './Popup.tsx'
import { useHold } from './useHold.ts'

type Filter = 'unread' | 'meetings' | 'muted' | null

export function passing(row: RailRow, filter: Filter): boolean {
  if (filter === 'unread') return row.unread > 0 || row.invited
  if (filter === 'meetings') return row.kind === 'meeting'
  return filter !== 'muted' || row.muted
}

function useRowMenu(row: RailRow) {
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
  return { items, choose }
}

function Row({ row, current, onOpen }: { row: RailRow; current: boolean; onOpen: (room: string) => void }) {
  const { t, locale } = useLink()
  const { items, choose } = useRowMenu(row)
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
      {isOpen ? <Choices anchor={place} label={name} items={items} onChoose={choose} onClose={() => setOpen(false)} /> : null}
    </li>
  )
}

function Away({ rows, open, onOpen }: { rows: RailRow[]; open: string; onOpen: (room: string) => void }) {
  const { t } = useLink()
  const [isShown, show] = useState(false)
  if (rows.length === 0) return null
  return (
    <>
      <button type="button" className="more-row quiet" aria-expanded={isShown} onClick={() => show(!isShown)}>{t(isShown ? 'channel.lessHidden' : 'channel.allHidden').replace('{count}', String(rows.length))}</button>
      {isShown ? <ul>{rows.map((row) => <Row key={row.id} row={row} current={row.id === open} onOpen={onOpen} />)}</ul> : null}
    </>
  )
}

function Group({ group, open, onOpen, isFiltered }: { group: RailGroup; open: string; onOpen: (room: string) => void; isFiltered: boolean }) {
  const { t, tell } = useLink()
  const [isShut, setShut] = useState(group.shut === true && group.rows.every((row) => row.id !== open))
  const title = group.title || t(`rail.${group.id}`)
  const [, shelf] = /^shelf:(\d+)$/.exec(group.id) ?? []
  const news = group.rows.filter((row) => row.unread > 0).length
  if (group.rows.length === 0 && (isFiltered || group.away.length === 0) && ((group.team === null && shelf === undefined) || isFiltered)) return null
  return (
    <section>
      <h2>
          <button type="button" className={`fold${isShut ? '' : ' down'}`} aria-expanded={!isShut} onClick={() => setShut(!isShut)}><Icon name="fold" />{group.team === null ? null : <TeamSign name={title} />}<span className="name">{title}</span>{group.shut ? <span className="quiet shut">{t('team.shut')}</span> : null}{isShut && news > 0 ? <span className="dot" role="img" aria-label={t('rail.unread').replace('{count}', String(news))} /> : null}</button>
          {group.team === null || group.shut ? null : <Tool icon="plus" label={`${t('channel.new')}: ${title}`} onPress={() => tell('channelIn', String(group.team))} />}
          {group.team === null ? null : <Tool icon="more" label={`${t('team.about')}: ${title}`} onPress={() => tell('go', `/teams/${group.team}`)} />}
          {shelf === undefined ? null : <Tool icon="edit" label={`${t('shelf.edit')}: ${title}`} onPress={() => tell('shelf', shelf)} />}
        </h2>
      {isShut ? null : <ul>{group.rows.map((row) => <Row key={row.id} row={row} current={row.id === open} onOpen={onOpen} />)}</ul>}
      {isShut || isFiltered ? null : <Away rows={group.away} open={open} onOpen={onOpen} />}
      {!isShut && group.rows.length === 0 && group.away.length === 0 ? <p className="none">{t(group.team === null ? 'shelf.empty' : 'team.noChannel')}</p> : null}
    </section>
  )
}

function step(event: KeyboardEvent<HTMLElement>) {
  if (event.altKey || (event.key !== 'ArrowDown' && event.key !== 'ArrowUp')) return
  const all = [...event.currentTarget.querySelectorAll<HTMLElement>('.conv')]
  const at = all.findIndex((one) => one === document.activeElement)
  event.preventDefault()
  all[Math.max(0, Math.min(all.length - 1, at + (event.key === 'ArrowDown' ? 1 : -1)))]?.focus()
}

export function RailList() {
  const { t, rail, data, tell } = useLink()
  const [filter, setFilter] = useState<Filter>(null)
  const [going, setGoing] = useState<{ to: string; from: string } | null>(null)
  const current = going && going.from === data.room ? going.to : data.room
  const isChat = rail.area === 'chat'
  const offered = isChat ? (['unread', 'meetings', 'muted'] as const) : (['unread'] as const)
  const isFiltered = filter !== null
  const groups = rail.groups.map((group) => ({ ...group, rows: group.rows.filter((row) => passing(row, filter)) }))
  const rows = groups.flatMap((group) => group.rows)
  const open = (room: string) => {
    if (room === data.room && data.files === null) return document.querySelector<HTMLElement>('.composer .rich')?.focus()
    setGoing({ to: room, from: data.room })
    tell('go', pathOf(room))
  }
  return (
    <nav className="rail" aria-label={t(`nav.${rail.area}`)} onKeyDown={step}>
      <ListHead title={t(`nav.${rail.area}`)} filters={offered.map((id) => ({ id, label: t(`rail.only.${id}`) }))} chosen={filter ? [filter] : []} onFilter={(id) => setFilter(filter === id ? null : (id as Filter))} make={isChat ? { label: t('message.new'), does: 'message' } : { label: t('team.new'), does: 'team' }} />
      <div className="groups">
        {groups.map((group) => <Group key={group.id} group={group} open={current} onOpen={open} isFiltered={isFiltered} />)}
        {rows.length === 0 ? <p className="none">{t(isFiltered ? 'rail.nothing' : `rail.empty.${rail.area}`)}</p> : null}
        {rail.more ? <p className="none">{t('home.more')}</p> : null}
        {rail.area === 'teams' ? <button type="button" className="more-row" onClick={() => tell('go', '/channels')}><Icon name="search" /> {t('nav.browse')}</button> : null}
      </div>
    </nav>
  )
}
