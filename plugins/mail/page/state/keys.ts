export type Keys = Record<string, () => void>

const HOTKEY = /^(escape|enter|[a-zA-Z0-9/?.,#!*]( [a-z0-9])?)$/
const NAMES: Record<string, string> = { ArrowDown: 'j', ArrowUp: 'k', Escape: 'escape' }
const CHORD_MS = 1200

export const forPage = (keys: Keys): string[] => Object.keys(keys).filter((key) => HOTKEY.test(key))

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

const WORDS: Record<string, string> = {
  j: 'key.next', n: 'key.next', k: 'key.previous', p: 'key.previous', o: 'keys.open', enter: 'keys.open', u: 'back', x: 'choose', c: 'compose', z: 'undo',
  e: 'act.archive', m: 'act.mute', s: 'act.star', b: 'act.snooze', l: 'act.label', v: 'act.move', r: 'reply', a: 'reply.all', f: 'forward', '/': 'search', '#': 'act.trash', '!': 'act.spam', I: 'act.read', U: 'act.unread', '?': 'keys',
  '* a': 'keys.all', '* n': 'keys.all', '* u': 'keys.some', '* s': 'keys.some', 'g i': 'place.inbox', 'g s': 'place.starred', 'g b': 'place.snoozed', 'g t': 'place.sent', 'g d': 'place.drafts', 'g a': 'place.all',
}

export const keyName = (key: string): string => WORDS[key] ?? 'keys'
