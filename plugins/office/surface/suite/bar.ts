import { useEffect, useRef } from 'react'
import type { Saving } from '../core/saving.ts'
import { sought } from '../core/sought.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { commandsOf, foremost, numbered } from '../ui/found.ts'
import type { Action, Host, Tab } from '../ui/ribbon.ts'
import type { Area } from './app.ts'

const REST_MS = 300
const MOST = 300

const OWN: Readonly<Record<string, Action>> = {
  undo: { id: 'edit.undo', words: ['Undo', 'Rückgängig'] },
  redo: { id: 'edit.redo', words: ['Redo', 'Wiederholen'] },
  comments: { id: 'ui.comments', words: ['Comments', 'Kommentare'] },
  find: { id: 'ui.find', words: ['Find', 'Suchen'] },
}

type Held = { surface: Area; saving: Saving; host: Host; tabs: readonly Tab[]; comments: boolean; onHome: () => void }

function useTold(surface: Area, told: unknown): void {
  const now = JSON.stringify(told)
  useEffect(() => void surface.send('bar', JSON.parse(now)), [surface, now])
}

function useCommands(surface: Area, tabs: readonly Tab[], host: Host): (id: string) => Action | undefined {
  const say = useWords()
  const { current: numbers } = useRef(numbered())
  const known = useRef<ReadonlyMap<string, Action>>(new Map())
  const last = useRef('')
  useEffect(() => {
    const timer = setTimeout(() => {
      const listed = numbers.of(foremost(commandsOf(tabs), MOST))
      known.current = new Map(listed.map(({ key, action }) => [key, action]))
      const told = { all: listed.map(({ key, action }) => ({ id: key, label: say(action.words) })), off: listed.filter(({ action }) => host.off(action.id)).map(({ key }) => key) }
      const now = JSON.stringify(told)
      if (now === last.current) return
      last.current = now
      surface.send('commands', told)
    }, REST_MS)
    return () => clearTimeout(timer)
  })
  return (id) => known.current.get(id)
}

function useHeard(surface: Area, saving: Saving, run: (action: string) => void, onHome: () => void): void {
  const latest = useRef({ run, onHome })
  latest.current = { run, onHome }
  useEffect(() => {
    const heard: Readonly<Record<string, (data: string) => void>> = {
      run: (id) => latest.current.run(id),
      find: (text) => {
        sought.set({ text })
        if (sought.get().text !== null) latest.current.run('find')
      },
      home: () => latest.current.onHome(),
      changed: (version) => {
        if (saving.live?.on) return saving.live.outside(version)
        if (['saved', 'locked'].includes(saving.store.get().state)) surface.send('reload')
      },
    }
    const away = () => {
      void saving.now()
      surface.send('away')
    }
    const back = () => surface.send('back')
    const stop = surface.onMessage(({ type, data }) => heard[type]?.(String(data)))
    addEventListener('blur', away)
    addEventListener('focus', back)
    return () => {
      stop()
      removeEventListener('blur', away)
      removeEventListener('focus', back)
    }
  }, [surface, saving])
}

export function useBar({ surface, saving, host, tabs, comments, onHome }: Held): void {
  const { renewing } = useStore(saving.store, (held) => held)
  useTold(surface, { state: saving.shown, undo: !host.off('edit.undo'), redo: !host.off('edit.redo'), comments, unsaved: saving.unsaved || renewing })
  const commandOf = useCommands(surface, tabs, host)
  const run = (id: string) => {
    const action = OWN[id] ?? commandOf(id)
    if (action && !host.off(action.id)) host.run(action)
  }
  useHeard(surface, saving, run, onHome)
}
