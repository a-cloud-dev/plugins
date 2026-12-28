export type Keys = Record<string, () => void>

const NAMES: Record<string, string> = { ArrowDown: 'j', ArrowUp: 'k', Escape: 'escape' }
const CHORD_MS = 1200

export function listener(): (keys: Keys, key: string, now?: number) => void {
  let before = ''
  let since = 0
  return (keys, key, now = Date.now()) => {
    const name = NAMES[key] ?? key
    const chord = before !== '' && now - since < CHORD_MS ? keys[`${before} ${name}`] : undefined
    before = ''
    if (chord) return chord()
    if (Object.keys(keys).some((held) => held.startsWith(`${name} `))) {
      before = name
      since = now
      return
    }
    keys[name]?.()
  }
}

const WORDS: Record<string, Record<string, string>> = {
  'keys.go': { 'g i': 'place.inbox', 'g s': 'place.starred', 'g b': 'place.snoozed', 'g t': 'place.sent', 'g d': 'place.drafts', 'g a': 'place.all' },
  'keys.list': {
    j: 'key.next', n: 'key.next', k: 'key.previous', p: 'key.previous', o: 'key.open', enter: 'key.open', u: 'back', x: 'choose',
    '* a': 'keys.all', '* n': 'keys.none', '* r': 'keys.read', '* u': 'keys.unread', '* s': 'keys.starred', '* t': 'keys.unstarred',
  },
  'keys.act': {
    c: 'compose', r: 'reply', a: 'reply.all', f: 'forward', e: 'act.archive', '#': 'act.trash', '!': 'act.spam', s: 'act.star', b: 'act.snooze', l: 'act.label', v: 'act.move', m: 'act.mute',
    I: 'act.read', U: 'act.unread', z: 'undo',
  },
}

export const named = (keys: Keys) => Object.entries(WORDS).flatMap(([group, words]) => Object.entries(words).flatMap(([key, name]) => (keys[key] ? [{ key, name, group }] : [])))
