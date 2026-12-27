import { Film, Play, Repeat, Volume2 } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { Tick } from '../../ui/Tick.tsx'
import { button, menu, type Control, type Tab } from '../../ui/ribbon.ts'
import type { Model } from '../model.ts'
import { arrange } from './common.ts'
import { sizeGroup } from './shape.tsx'

const VOLUMES: readonly (readonly [number, Words])[] = [
  [0.33, ['Low', 'Leise']],
  [0.66, ['Medium', 'Mittel']],
  [1, ['High', 'Laut']],
  [0, ['Mute', 'Stumm']],
]

export const mediaTools = (model: Model): Tab => {
  const clip = (model.state.status.shape?.data.kind ?? {}) as Record<string, unknown>
  const tick = (key: string, held: string, words: Words): Control => ({ kind: 'own', key, words, draw: () => <Tick words={words} on={clip[held] === true} onChange={(on) => model.run({ id: 'media.options', params: { [key]: on }, words })} /> })
  return {
    key: 'mediaTools',
    words: ['Playback', 'Wiedergabe'],
    context: true,
    groups: [
      { key: 'edit', words: ['Edit', 'Bearbeiten'], icon: Film, blocks: [{ big: button('ui.trim', ['Trim and fade', 'Kürzen und Blenden'], Film) }] },
      {
        key: 'options',
        words: ['Options', 'Optionen'],
        icon: Play,
        blocks: [
          { big: menu('', ['Volume', 'Lautstärke'], Volume2, VOLUMES.map(([volume, words]) => ({ id: 'media.options', params: { volume }, words, on: () => clip.volume === volume }))) },
          { stack: [tick('autoplay', 'autoplay', ['Start automatically', 'Automatisch starten']), tick('fullScreen', 'fullScreen', ['Play full screen', 'Im Vollbildmodus wiedergeben']), tick('hide', 'hideWhileNotPlaying', ['Hide when not playing', 'Ausblenden, wenn keine Wiedergabe erfolgt'])] },
          { stack: [tick('loop', 'loopPlay', ['Loop until stopped', 'Endlos weiterspielen']), tick('rewind', 'rewind', ['Rewind after playing', 'Nach Wiedergabe zurückspulen'])] },
        ],
      },
      { ...arrange, icon: Repeat },
      sizeGroup(model),
    ],
  }
}
