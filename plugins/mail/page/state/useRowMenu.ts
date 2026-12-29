import { useEffect, useState, useT, type IconName } from '@a-cloud/ui'
import type { MenuEntry } from '../../surface/list/types.ts'
import type { Answer } from '../parts/MessageCard.tsx'
import type { Asked } from '../parts/DeedBar.tsx'
import type { Texts } from '../shared/format.ts'
import { mailPath, shownBox } from '../shared/paths.ts'
import type { Act, Conversation } from '../shared/types.ts'
import { actsFor } from './deeds.ts'
import type { Mailbox } from './useMailbox.ts'
import { useGoing } from '../shared/visit.ts'

type Uses = { box: Mailbox; open: Conversation | null; asked: Asked; ask: (asked: Asked) => void; answer: (kind: Answer) => void; isSeen: boolean }

const ANSWERS = ['reply', 'all', 'forward']
const UNSEEN_MS = 700
const PICKED = ['snooze', 'move', 'label']

const SIGNS: Record<string, [IconName, string?]> = {
  reply: ['reply', 'r'], all: ['reply-all', 'a'], forward: ['forward', 'f'], archive: ['archive', 'e'], trash: ['trash', '#'], delete: ['trash'], inbox: ['inbox'], unsnooze: ['inbox'],
  read: ['eye', 'shift+i'], unread: ['eye', 'shift+u'], snooze: ['clock', 'b'], move: ['folder', 'v'], label: ['tag', 'l'], mute: ['muted', 'm'], unmute: ['bell', 'm'], spam: ['spam', '!'], search: ['search'], leave: ['close'],
}

function menuFor(t: Texts, place: string, isWritable: boolean): MenuEntry[] {
  const direct = actsFor(place).filter((act) => act !== 'read' && act !== 'snooze')
  if (direct.length === 0) return []
  const isAway = place === 'spam' || place === 'trash'
  const entry = (group: number, id: string, label: string, only: MenuEntry['for'] = ''): MenuEntry => {
    const [icon, keys] = SIGNS[id] ?? ['check']
    return { group, id, label, icon, ...(keys && { keys }), ...(id === 'delete' && { danger: true }), for: only }
  }
  if (place === 'drafts') return [entry(0, 'trash', t('act.discard'))]
  return [
    ...(isAway || !isWritable ? [] : [entry(0, 'reply', t('reply')), entry(0, 'all', t('reply.all')), entry(0, 'forward', t('forward'))]),
    ...direct.map((act) => entry(1, act, t(`act.${act}`))),
    entry(1, 'read', t('act.read'), 'unread'),
    entry(1, 'unread', t('act.unread'), 'seen'),
    ...(isAway || place === 'snoozed' ? [] : [entry(1, 'snooze', t('act.snooze'))]),
    entry(2, 'move', t('act.move')),
    entry(2, 'label', t('act.label')),
    ...(isAway ? [] : [entry(2, 'mute', t('act.mute'), 'heard'), entry(2, 'unmute', t('act.unmute'), 'muted'), entry(2, 'spam', t('act.spam'))]),
    ...(place === 'sent' ? [] : [entry(3, 'search', t('sender.search'))]),
    ...(isAway || place === 'sent' ? [] : [entry(3, 'leave', t('unsubscribe'), 'news')]),
  ]
}

export function useRowMenu({ box, open, asked, ask, answer, isSeen }: Uses) {
  const visit = useGoing()
  const t = useT()
  const [meant, setMeant] = useState<string[]>([])
  const [leaving, setLeaving] = useState('')
  const [waiting, setWaiting] = useState<{ id: string; kind: Answer } | null>(null)
  useEffect(() => {
    if (!waiting || open?.id !== waiting.id) return
    const begin = () => {
      setWaiting(null)
      answer(waiting.kind)
    }
    if (isSeen) return begin()
    const timer = setTimeout(begin, UNSEEN_MS)
    return () => clearTimeout(timer)
  }, [open?.id, waiting, isSeen])
  useEffect(() => {
    if (asked === '') setMeant([])
  }, [asked])
  const pick = (talks: string[], wanted: Asked) => {
    setMeant(talks)
    ask(wanted)
  }
  const choose = (id: string, wanted: string) => {
    const talks = box.chosen.includes(id) ? box.chosen : [id]
    if (PICKED.includes(wanted)) return pick(talks, wanted as Asked)
    if (ANSWERS.includes(wanted)) {
      setWaiting({ id, kind: wanted as Answer })
      return open?.id === id ? undefined : box.open(id)
    }
    if (wanted === 'leave') return setLeaving(id)
    if (wanted !== 'search') return void box.act({ act: wanted as Act, talks })
    const address = box.rows.find((row) => row.id === id)?.address ?? ''
    void visit('get', mailPath({ place: 'inbox', query: `from:${address}`, unread: false }))
  }
  const act = (id: string, wanted: Act) => (wanted === 'snooze' ? pick([id], 'snooze') : void box.act({ act: wanted, talks: [id] }))
  const entries = menuFor(t, box.where.place, shownBox() === '')
  const reply = (kind: Answer) => (open ? answer(kind) : entries.some((entry) => entry.id === kind) ? choose(box.current, kind) : undefined)
  return { entries, reply, left: box.rows.find((row) => row.id === leaving), stay: () => setLeaving(''), meant: asked === '' ? [] : meant, choose, act }
}
