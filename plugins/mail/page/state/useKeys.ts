import type { Answer } from '../parts/MessageCard.tsx'
import type { Asked } from '../parts/DeedBar.tsx'
import type { Teller } from '../shared/act.ts'
import { placePath } from '../shared/paths.ts'
import type { Act, Mail, Row } from '../shared/types.ts'
import type { Keys } from './keys.ts'
import type { Mailbox } from './useMailbox.ts'
import { useGoing } from '../shared/visit.ts'

type Uses = {
  view: Mail
  box: Mailbox
  onCompose: () => void
  teller: Teller
  listed: boolean
  starred: boolean
  muted: boolean
  run: (act: Act) => void
  ask: (asked: Asked) => void
  answer: (kind: Answer) => void
  openRow: (id: string) => void
}

function shownFirst({ view, box }: Uses, keys: Keys): Keys {
  if (view.open || box.isLed || box.chosen.length > 0) return keys
  return Object.fromEntries(Object.keys(keys).map((key) => [key, box.lead]))
}

function walking({ view, box, listed, openRow }: Uses): Keys {
  const { open, frame } = view
  const isSplit = frame.prefs.pane !== 'none'
  const step = (by: 1 | -1) => {
    if (open && !isSplit) return box.beside(by) === '' ? undefined : box.open(box.beside(by))
    const next = box.rows[box.rows.findIndex((row) => row.id === box.current) + by]
    if (!next) return
    box.setCurrent(next.id)
    if (open) box.open(next.id)
  }
  return {
    j: () => step(1),
    k: () => step(-1),
    n: () => step(1),
    p: () => step(-1),
    o: () => (box.current ? openRow(box.current) : undefined),
    enter: () => (listed && box.current ? openRow(box.current) : undefined),
    u: () => (open ? box.close() : undefined),
  }
}

function choosing({ box }: Uses): Keys {
  const pick = (of: (row: Row) => boolean) => () => box.choose(box.rows.filter(of).map((row) => row.id))
  return {
    x: () => (box.current ? box.toggle(box.current, false) : undefined),
    '* a': pick(() => true),
    '* n': () => box.choose([]),
    '* r': pick((row) => !row.unread),
    '* u': pick((row) => row.unread),
    '* s': pick((row) => row.starred),
    '* t': pick((row) => !row.starred),
  }
}

function acting({ view, run, ask, starred, muted }: Uses): Keys {
  const star = { s: () => run(starred ? 'unstar' : 'star') }
  if (!view.open && view.place === 'scheduled') return {}
  if (!view.open && view.place === 'drafts') return { ...star, '#': () => run('trash') }
  return {
    ...star,
    e: () => run('archive'),
    '#': () => run('trash'),
    '!': () => run('spam'),
    m: () => run(muted ? 'unmute' : 'mute'),
    I: () => run('read'),
    U: () => run('unread'),
    b: () => ask('snooze'),
    l: () => ask('label'),
    v: () => ask('move'),
  }
}

export function useKeys(uses: Uses): Keys {
  const visit = useGoing()
  const { view, onCompose, teller, answer } = uses
  const { frame, open } = view
  const newest = open?.messages.findLast((one) => !one.draft && !one.leaving)
  const several = (newest?.to.length ?? 0) + (newest?.cc.length ?? 0) > 1
  const { u, ...steps } = walking(uses)
  const { x, ...picks } = choosing(uses)
  const go = (name: string) => () => void visit('get', placePath(name))
  return {
    ...shownFirst(uses, { ...steps, x, ...acting(uses), r: () => answer(frame.prefs.reply_all && several ? 'all' : 'reply'), a: () => answer('all'), f: () => answer('forward') }),
    ...picks,
    u,
    c: onCompose,
    z: () => void teller.takeBack(),
    'g i': go('inbox'),
    'g s': go('starred'),
    'g b': go('snoozed'),
    'g t': go('sent'),
    'g d': go('drafts'),
    'g a': go('all'),
  }
}
