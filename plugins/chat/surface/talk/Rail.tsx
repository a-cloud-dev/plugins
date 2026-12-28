import { useCallback, useRef, useState, type KeyboardEvent } from 'react'
import { pathOf } from '../../page/shared/rooms.ts'
import type { Rail, RailGroup, RailRow } from '../../page/shared/rail.ts'
import { useLink } from './context.ts'
import { TeamSign } from './Face.tsx'
import { Icon, Tool } from './icons.tsx'
import { ListHead } from './ListHead.tsx'
import { Row } from './RailRow.tsx'
import { writeIn } from './ready.ts'
import { Welcome } from './Welcome.tsx'

export const isEmpty = (rail: Rail): boolean => rail.groups.every((group) => group.rows.length === 0 && group.away.length === 0)

type Filter = 'unread' | 'meetings' | 'muted' | null

function passing(row: RailRow, filter: Filter): boolean {
  if (filter === 'unread') return row.unread > 0 || row.invited
  if (filter === 'meetings') return row.kind === 'meeting'
  return filter !== 'muted' || row.muted
}

function Away({ rows, open, onOpen }: { rows: RailRow[]; open: string; onOpen: (room: string) => void }) {
  const { t, locale } = useLink()
  const [isShown, show] = useState(false)
  if (rows.length === 0) return null
  return (
    <>
      <button type="button" className="more-row quiet" aria-expanded={isShown} onClick={() => show(!isShown)}>{t(isShown ? 'channel.lessHidden' : 'channel.allHidden').replace('{count}', String(rows.length))}</button>
      {isShown ? <ul>{rows.map((row) => <Row key={row.id} row={row} current={row.id === open} onOpen={onOpen} t={t} locale={locale} />)}</ul> : null}
    </>
  )
}

function Group({ group, open, onOpen, isFiltered }: { group: RailGroup; open: string; onOpen: (room: string) => void; isFiltered: boolean }) {
  const { t, tell, locale } = useLink()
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
      {isShut ? null : <ul>{group.rows.map((row) => <Row key={row.id} row={row} current={row.id === open} onOpen={onOpen} t={t} locale={locale} />)}</ul>}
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
  const { t, rail, data, tell, beside } = useLink()
  const here = beside ?? data.room
  const [filter, setFilter] = useState<Filter>(null)
  const [going, setGoing] = useState<{ to: string; from: string } | null>(null)
  const current = going && going.from === here ? going.to : here
  const isChat = rail.area === 'chat'
  const offered = isChat ? (['unread', 'meetings', 'muted'] as const) : (['unread'] as const)
  const isFiltered = filter !== null
  const groups = rail.groups.map((group) => ({ ...group, rows: group.rows.filter((row) => passing(row, filter)) }))
  const rows = groups.flatMap((group) => group.rows)
  const open = (room: string) => {
    if (beside === null && room === data.room) return writeIn(document.querySelector<HTMLElement>('.composer .rich'))
    setGoing({ to: room, from: here })
    tell('go', pathOf(room))
  }
  const latest = useRef(open)
  latest.current = open
  const onOpen = useCallback((room: string) => latest.current(room), [])
  return (
    <nav className="rail" aria-label={t(`nav.${rail.area}`)} onKeyDown={step}>
      <ListHead title={t(`nav.${rail.area}`)} filters={offered.map((id) => ({ id, label: t(`rail.only.${id}`) }))} chosen={filter ? [filter] : []} onFilter={(id) => setFilter(filter === id ? null : (id as Filter))} make={isChat ? { label: t('message.new'), does: 'message' } : { label: t('team.new'), does: 'team' }} />
      <div className="groups">
        {groups.map((group) => <Group key={group.id} group={group} open={current} onOpen={onOpen} isFiltered={isFiltered} />)}
        {rows.length > 0 ? null : <p className="none">{t(isFiltered ? 'rail.nothing' : `rail.empty.${rail.area}`)}</p>}
        {isChat && isEmpty(rail) ? <div className="only-small"><Welcome /></div> : null}
        {rail.more ? <p className="none">{t('home.more')}</p> : null}
        {rail.area === 'teams' ? <button type="button" className="more-row" onClick={() => tell('go', '/channels')}><Icon name="search" /> {t('nav.browse')}</button> : null}
      </div>
    </nav>
  )
}
