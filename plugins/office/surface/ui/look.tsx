import type { Words } from '../core/words.ts'
import { Palette } from './Colours.tsx'
import type { Action, Entry } from './ribbon.ts'

export const SIZES = [8, 9, 10, 10.5, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 36, 48, 72]

type Host = { run: (action: Action) => void }

export const colourEntry = (host: Host, id: string, words: Words, none: Words | undefined, value: string | null, cleared: string | null): Entry => ({
  key: id,
  draw: (close) => (
    <Palette
      value={value}
      none={none}
      onChoose={(colour) => {
        close()
        host.run({ id, params: { color: colour ?? cleared }, words })
      }}
    />
  ),
})
