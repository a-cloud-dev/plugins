import type { SurfaceAnchor } from '@a-cloud/ui/surface'
import { memo, useRef } from 'react'
import { shortOf } from '../../page/shared/clock.ts'
import type { RailRow } from '../../page/shared/rail.ts'
import { useHold, useLink, useMenu, useRun } from './context.ts'
import { rowEntries } from './entries.ts'
import { Heap, RoomFace } from './Face.tsx'
import { Icon, KitIcon, Tool } from './icons.tsx'
import type { Link } from './link.ts'

function useDoings(row: RailRow) {
  const { t, rail, data, tell } = useLink()
  const run = useRun()
  const at = `/c/${row.id}`
  const hide = () => {
    if (row.hidden) return void run(`${at}/place`, { hidden: false })
    const isChat = rail.area === 'chat'
    void run(`${at}/place`, { hidden: true }, isChat ? 'chat.hidden' : 'channel.hidden').then((ok) => (ok && data.room === row.id ? tell('go', isChat ? '/' : '/teams') : undefined))
  }
  const choose = (id: string) => {
    if (id === 'pin') void run(`${at}/place`, { starred: !row.starred })
    else if (id === 'hide') hide()
    else if (id === 'mute') void run(`${at}/notify`, { notify: row.muted ? 'everything' : 'nothing' }, row.muted ? 'note.unmuted' : 'note.muted')
    else if (id === 'fresh') tell('shelfWith', row.id)
    else if (id === 'read') void run(`${at}/${row.unread > 0 ? 'seen' : 'unread'}`, {})
    else void run(`${at}/place`, { shelf: id === 'out' ? null : Number(id.slice(5)), moved: true })
  }
  return { entries: () => rowEntries(row, rail.area, rail.shelves, t), choose }
}

type Props = { row: RailRow; current: boolean; onOpen: (room: string) => void; t: Link['t']; locale: string }

const isSame = (one: Props, other: Props): boolean => one.current === other.current && one.t === other.t && one.locale === other.locale && one.onOpen === other.onOpen && JSON.stringify(one.row) === JSON.stringify(other.row)

export const Row = memo(function Row({ row, current, onOpen, t, locale }: Props) {
  const place = useRef<HTMLButtonElement>(null)
  const menu = useMenu()
  const { entries, choose } = useDoings(row)
  const isNew = row.unread > 0 || row.invited
  const hasSigns = isNew || row.muted || row.level !== ''
  const name = row.name.trim() || t('room.nameless')
  const isChannel = row.kind === 'channel'
  const state = row.presence === undefined ? '' : t(`presence.${row.presence}`)
  const open = (at: SurfaceAnchor) => void menu(name, entries(), at, choose)
  useHold(place, open)
  return (
    <li className={`${isNew ? 'new' : ''}${isChannel ? ' flat' : ''}`} onContextMenu={(event) => { event.preventDefault(); open(event.nativeEvent) }}>
      <button ref={place} type="button" className="conv" aria-current={current ? 'page' : undefined} onClick={() => onOpen(row.id)}>
        {isChannel ? null : row.mates && row.mates.length > 1 ? <Heap names={row.mates} /> : <RoomFace name={name} kind={row.kind} presence={row.presence} />}
        <span className="named">{name}{state === '' ? null : <span className="spoken">{`, ${state}`}</span>}{row.locked ? <Icon name="lock" /> : null}</span>
        {row.at && !isChannel ? <time dateTime={row.at}>{shortOf(row.at, locale)}</time> : null}
        {isChannel ? null : <span className="last">{row.invited ? t('nav.invited') : row.draft ? `${t('rail.draft')} ` : ''}{row.invited ? '' : row.words || (row.at === null ? t('feed.empty') : row.locked ? t('rail.sealed') : '')}</span>}
        {hasSigns ? <span className="signs">
          {row.muted ? <KitIcon name="muted" label={t('notify.nothing')} /> : null}
          {row.level === '' ? null : <span className="weight" role="img" aria-label={t(`level.${row.level}`)}><Icon name="important" /></span>}
          {row.unread > 0 || row.invited ? <span className={row.loud ? 'dot loud' : 'dot'} role="img" aria-label={t('rail.unread').replace('{count}', String(row.unread))}>{row.loud ? '@' : ''}</span> : null}
        </span> : null}
      </button>
      <span className="act"><Tool icon="more" label={`${t('more')}: ${name}`} opens tabbable={false} onPress={(event) => open(event.currentTarget)} /></span>
    </li>
  )
}, isSame)
