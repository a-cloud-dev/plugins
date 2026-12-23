export type Keys = Record<string, () => void>

const HOTKEY = /^(escape|enter|[a-z0-9/?.,]( [a-z0-9])?)$/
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
