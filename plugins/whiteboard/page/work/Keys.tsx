import { Hotkey, useT } from '@a-cloud/ui'

const KEYS = {
  tools: [
    ['v', 'key.v'],
    ['h', 'key.h'],
    ['n', 'key.n'],
    ['t', 'key.t'],
    ['s', 'key.s'],
    ['a', 'key.a'],
    ['p', 'key.p'],
    ['m', 'key.m'],
    ['e', 'key.e'],
    ['f', 'key.f'],
    ['c', 'key.c'],
  ],
  things: [
    ['enter', 'key.enter'],
    ['tab', 'key.tab'],
    ['shift+tab', 'key.shift-tab'],
    ['arrows', 'key.arrows'],
    ['alt+arrows', 'key.alt-arrows'],
    ['mod+arrows', 'key.mod-arrows'],
    ['mod+a', 'key.mod-a'],
    ['mod+d', 'key.mod-d'],
    ['mod+g', 'key.mod-g'],
    ['mod+shift+g', 'key.mod-shift-g'],
    ['mod+shift+l', 'key.mod-shift-l'],
    ['mod+]', 'key.mod-front'],
    ['mod+[', 'key.mod-back'],
    ['delete', 'key.delete'],
  ],
  board: [
    ['shift+1', 'key.shift-1'],
    ['shift+2', 'key.shift-2'],
    ['mod+0', 'key.mod-0'],
    ['mod+f', 'key.mod-f'],
    ['mod+z', 'key.mod-z'],
    ['mod+shift+z', 'key.mod-shift-z'],
    ['mod+p', 'key.mod-p'],
  ],
} as const

export function Keys() {
  const t = useT()
  return (
    <>
      {KEYS.tools.map(([keys, label]) => (
        <Hotkey key={label} keys={keys} label={t(label)} group={t('keys.tools')} />
      ))}
      {KEYS.things.map(([keys, label]) => (
        <Hotkey key={label} keys={keys} label={t(label)} group={t('keys.things')} />
      ))}
      {KEYS.board.map(([keys, label]) => (
        <Hotkey key={label} keys={keys} label={t(label)} group={t('keys.board')} />
      ))}
    </>
  )
}
