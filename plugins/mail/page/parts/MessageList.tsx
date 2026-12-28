import { Surface, useState, useSurface, useT } from '@a-cloud/ui'
import { excerpt } from '../../surface/list/marks.ts'
import type { Action, ListData, ListRow, Sought, MenuEntry } from '../../surface/list/types.ts'
import { fileTitle, full, headline, short, soon, type Texts } from '../shared/format.ts'
import type { Act, Frame, Row } from '../shared/types.ts'
import { actsFor } from '../state/deeds.ts'
import type { Stand } from '../state/useListing.ts'
import type { Mailbox } from '../state/useMailbox.ts'

type Props = { frame: Frame; box: Mailbox; marked: Sought; end: string; open: string; height?: number; menu: MenuEntry[]; onMenu: (id: string, wanted: string) => void; onKey: (key: string) => void; onAct: (act: Act, id: string) => void; onOpen: (id: string) => void }

const PREVIEW = 160
const LONGEST = 200
const AT_ONCE = 120
const MOST = 10_000

function drawn(t: Texts, frame: Frame, row: Row, place: string, sought: string[]): ListRow {
  const names = row.people.map((name) => (name === '' ? t('me') : name))
  const people = [...new Set(names)].slice(0, 4).join(', ').slice(0, LONGEST)
  const who = row.to ? `${t('to')}: ${people || t('nobody')}` : people
  const at = place === 'snoozed' && row.until ? row.until : row.at
  const coming = place === 'snoozed' || place === 'scheduled'
  const labels = row.labels.flatMap((keyword) => (place === `label:${keyword}` ? [] : (frame.labels.find((label) => label.keyword === keyword) ?? [])))
  const subject = row.subject.slice(0, LONGEST) || t('subject.none')
  const preview = excerpt(row.preview, sought).slice(0, PREVIEW)
  return {
    id: row.id,
    face: headline(row.face || t('nobody'), LONGEST),
    who,
    drafts: row.drafts > 0 ? t('draft') : '',
    count: row.count,
    subject,
    preview,
    labels: labels.map(({ name, colour }) => ({ name, colour })),
    unread: row.unread,
    starred: row.starred,
    files: row.files,
    tiles: row.tiles.map((tile) => ({ key: `${tile.message}-${tile.index}`, name: fileTitle(tile.name) })),
    further: row.further,
    muted: row.muted,
    leave: row.leave !== null && !['spam', 'trash'].includes(place),
    snoozed: row.until !== null,
    when: coming ? soon(t, at) : short(t, at),
    full: full(t, at),
    section: row.section,
    spoken: [row.unread ? t('unread') : '', row.count > 1 ? `${who} ${row.count}` : who, row.drafts > 0 ? t('draft') : '', subject, full(t, at), row.starred ? t('starred') : '', row.files ? t('attachments') : '', ...labels.map((label) => label.name), row.muted ? t('muted') : '', frame.prefs.previews ? preview : ''].filter(Boolean).join(', '),
  }
}

function useNear(rows: Row[], start: string) {
  const [near, setNear] = useState(start)
  const at = rows.findIndex((row) => row.id === near)
  const from = Math.max(0, Math.min(at - AT_ONCE / 2, rows.length - AT_ONCE))
  return { sent: rows.slice(from, from + AT_ONCE), setNear }
}

export function MessageList({ frame, box, marked, end, open, height, menu, onMenu, onKey, onAct, onOpen }: Props) {
  const t = useT()
  const surface = useSurface()
  const { place } = box.where
  const acts = actsFor(place) as Action[]
  const { sent: near, setNear } = useNear(box.rows, box.stand?.id ?? '')
  const data: ListData = {
    order: box.rows.map((row) => row.id),
    rows: near.map((row) => drawn(t, frame, row, place, marked.text)),
    chosen: near.flatMap((row) => (box.chosen.includes(row.id) ? [row.id] : [])),
    current: box.current,
    led: box.isLed,
    open,
    stand: box.stand,
    marked,
    more: box.more && box.rows.length < MOST,
    end,
    previews: frame.prefs.previews,
    density: frame.prefs.density,
    sections: { important: t('section.important'), unread: t('unread'), starred: t('place.starred'), rest: t('section.rest') },
    acts,
    menu,
    swipe: acts[0] ?? '',
    selectable: place !== 'scheduled',
    words: {
      choose: t('choose'),
      star: t('act.star'),
      unstar: t('act.unstar'),
      read: t('act.read'),
      unread: t('act.unread'),
      muted: t('muted'),
      leave: t('unsubscribe'),
      loading: t('loading'),
      archive: t('act.archive'),
      trash: place === 'drafts' ? t('act.discard') : t('act.trash'),
      delete: t('act.delete'),
      snooze: t('act.snooze'),
      inbox: t('act.inbox'),
      unsnooze: t('act.unsnooze'),
    },
  }
  const heard = (type: string, sent: unknown) => {
    if (type === 'more') return void box.loadMore()
    if (type === 'lead') return box.lead()
    if (type === 'near') return setNear(String(sent))
    if (type === 'stand') return box.setStand(sent as Stand)
    if (type === 'open') return onOpen(String(sent))
    if (type === 'key') return onKey(String(sent))
    const { id, shift, act } = sent as { id: string; shift?: boolean; act?: Act }
    if (type === 'choose') return box.toggle(id, shift ?? false)
    if (type === 'file' && act) return box.openFile(id, act)
    if (type === 'menu' && act) return onMenu(id, act)
    if (type === 'act' && act) onAct(act, id)
  }
  return <Surface name="list" label={t('list')} surface={surface} data={data} height={height} onMessage={({ type, data: sent }) => heard(type, sent)} />
}
