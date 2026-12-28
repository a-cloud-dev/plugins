import { useState, type KeyboardEvent } from 'react'
import type { NoticeLine } from '../../page/generated.ts'
import { chosen, wayOf } from '../../page/shared/notices.ts'
import { shortOf } from '../../page/shared/clock.ts'
import { plainOf } from '../../page/shared/plain.ts'
import { useLink, useRun } from './context.ts'
import { Face } from './Face.tsx'
import { Icon, type IconName } from './icons.tsx'
import { ListHead } from './ListHead.tsx'

const KINDS = ['mention', 'answer', 'reaction', 'call'] as const
const SIGNS: Record<string, IconName> = { mention: 'mention', answer: 'answer', call: 'phone' }

function Row({ notice, current, onOpen }: { notice: NoticeLine; current: boolean; onOpen: () => void }) {
  const { t, locale } = useLink()
  const sign = SIGNS[notice.kind]
  const said = t(notice.direct && notice.kind !== 'call' ? `activity.here.${notice.kind}` : `activity.did.${notice.kind}`).replace('{name}', notice.name).replace('{place}', notice.room_name || t('room.nameless'))
  return (
    <li className={notice.seen ? undefined : 'new'}>
      <button type="button" className={`conv told-row${notice.kind === 'call' ? ' missed' : ''}`} aria-current={current ? 'page' : undefined} onClick={onOpen}>
        <span className="faced"><Face name={notice.name} /><span className="kind">{sign ? <Icon name={sign} /> : notice.sign}</span></span>
        <span className="named">{said}</span>
        <time dateTime={notice.at}>{shortOf(notice.at, locale)}</time>
        {notice.words === '' ? null : <span className="last">{plainOf(notice.words).slice(0, 160)}</span>}
        {notice.seen ? null : <span className="dot" role="img" aria-label={t('activity.new')} />}
      </button>
    </li>
  )
}

function step(event: KeyboardEvent<HTMLElement>) {
  if (event.altKey || (event.key !== 'ArrowDown' && event.key !== 'ArrowUp')) return
  const all = [...event.currentTarget.querySelectorAll<HTMLElement>('.conv')]
  const at = all.findIndex((one) => one === document.activeElement)
  event.preventDefault()
  all[Math.max(0, Math.min(all.length - 1, at + (event.key === 'ArrowDown' ? 1 : -1)))]?.focus()
}

export function ActivityList({ notices }: { notices: NoticeLine[] }) {
  const { t, tell, current } = useLink()
  const run = useRun()
  const [kind, setKind] = useState('')
  const [onlyUnread, setOnlyUnread] = useState(false)
  const [opened, setOpened] = useState<number | null>(null)
  const shown = chosen(notices, kind, onlyUnread)
  const known = notices.some((notice) => notice.id === opened)
  const filters = [{ id: 'unread', label: t('rail.only.unread') }, ...KINDS.map((id) => ({ id, label: t(`activity.only.${id}`) }))]
  const filter = (id: string) => (id === 'unread' ? setOnlyUnread(!onlyUnread) : setKind(kind === id ? '' : id))
  const isCurrent = (notice: NoticeLine) => (known ? notice.id === opened : notice.room === current.room && current.at !== null && (notice.root ?? notice.event) === current.at)
  const open = (notice: NoticeLine) => {
    setOpened(notice.id)
    tell('go', wayOf(notice))
  }
  return (
    <nav className="rail" aria-label={t('nav.activity')} onKeyDown={step}>
      <ListHead title={t('nav.activity')} filters={filters} chosen={[onlyUnread ? 'unread' : '', kind].filter((one) => one !== '')} onFilter={filter} />
      <div className="groups">
        <ul>{shown.map((notice) => <Row key={notice.id} notice={notice} current={isCurrent(notice)} onOpen={() => open(notice)} />)}</ul>
        {shown.length > 0 ? null : <p className="none">{t(kind !== '' || onlyUnread ? 'activity.nothing' : 'activity.about')}</p>}
        {notices.some((notice) => !notice.seen) ? <button type="button" className="link" onClick={() => void run('/activity', {}, 'unreads.allRead')}>{t('unreads.all')}</button> : null}
      </div>
    </nav>
  )
}
