import { useEffect } from 'react'
import type { SaveState } from '../core/saving.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { openPanel, takeTool, useFrame, useSession, type Host, type Panel } from './host.ts'

const SAFE: readonly string[] = ['saved', 'locked']
const PANELS: readonly string[] = ['all', 'comment', 'edit', 'pages', 'sign', 'form', 'combine', 'export', 'compress', 'protect', 'redact', 'compare', 'access', 'press', 'scan', 'measure'] satisfies Panel[]

const isPanel = (action: string): action is Panel => PANELS.includes(action)

export const isLosing = ({ session, saving }: Pick<Host, 'session' | 'saving'>): boolean => session.drafts.store.get().open || session.store.get().working > 0 || !SAFE.includes(saving.store.get().state)

type Now = { saved: SaveState; open: boolean; working: boolean; asking: boolean; loading: boolean }

export function stateOf({ saved, open, working, asking, loading }: Now): SaveState | 'open' | 'loading' {
  if (saved === 'saved' && working && !asking) return 'changed'
  if (loading && (saved === 'saved' || saved === 'locked')) return 'loading'
  return saved === 'saved' && (open || asking) ? 'open' : saved
}

function useAsking(host: Host): void {
  useEffect(() => {
    const ask = (event: BeforeUnloadEvent) => {
      if (isLosing(host)) event.preventDefault()
    }
    addEventListener('beforeunload', ask)
    return () => removeEventListener('beforeunload', ask)
  }, [host])
}

function useTelling({ surface, session, saving }: Host): void {
  const saved = useStore(saving.store, ({ state }) => state)
  const open = useStore(session.drafts.store, (held) => held.open)
  const working = useSession((state) => state.working > 0)
  const asking = useSession((state) => state.asking)
  const losing = open || working || !SAFE.includes(saved)
  const loading = useSession(({ editing }) => editing === 'loading')
  const undo = useSession(({ view }) => view.state?.undo ?? false)
  const redo = useSession(({ view }) => view.state?.redo ?? false)
  const print = useSession(({ view }) => view.state?.allows.print ?? true)
  const panel = useFrame((frame) => frame.panel)
  const state = stateOf({ saved, open, working, asking, loading })
  useEffect(() => surface.send('state', { state, undo, redo, print, panel, losing }), [surface, state, undo, redo, print, panel, losing])
}

function useHearing(host: Host): void {
  const say = useWords()
  useEffect(() => {
    const { surface, session, saving, frame } = host
    let warned = false
    const home = async () => {
      host.place.now()
      if (((await saving.now()) && !isLosing(host)) || warned) return surface.send('home')
      warned = true
      frame.set({ told: say(['Your last changes are not saved. Click once more to leave without them.', 'Deine letzten Änderungen sind nicht gespeichert. Klicke noch einmal, um ohne sie zu gehen.']) })
    }
    const runs: Record<string, () => unknown> = {
      undo: () => session.undo(),
      redo: () => session.redo(),
      print: host.print,
      about: () => frame.set({ dialog: 'about' }),
      home,
    }
    const run = (action: string) => {
      if (isPanel(action)) return openPanel(host, frame.get().panel === action ? null : action)
      void runs[action]?.()
    }
    const find = (words: string) => {
      takeTool(host, 'select')
      frame.set({ search: { ...frame.get().search, open: true, words } })
    }
    return surface.onMessage(({ type, data }) => {
      if (type === 'run') run(String(data))
      if (type === 'find') find(String(data))
    })
  }, [host, say])
}

export function useBar(host: Host): void {
  useAsking(host)
  useTelling(host)
  useHearing(host)
}
