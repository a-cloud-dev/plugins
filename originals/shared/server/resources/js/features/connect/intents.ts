import { router } from '@inertiajs/react'
import { currentPath, handoff, type Handoff } from '@/ui/hooks/handoff'
import { useLoadOnChange } from '@/ui/hooks/useLoadOnChange'

export type PersonRef = { name: string; email?: string | null; username?: string | null }
export type FileRef = { id: number; name: string; link: string }

export type Intents = {
  mail: { to?: readonly PersonRef[]; subject?: string; text?: string; files?: readonly FileRef[] }
  calendar: { title?: string; description?: string; guests?: readonly PersonRef[]; meeting?: boolean }
  chat: { people?: readonly PersonRef[]; text?: string; file?: FileRef; call?: 'audio' | 'video'; meeting?: 'start' | 'join' }
  projects: { summary?: string; description?: string; file?: FileRef }
  contacts: { name?: string; email?: string }
  wiki: { title?: string; text?: string }
}

export type IntentApp = keyof Intents

const handoffs: { [App in IntentApp]: Handoff<Intents[App]> } = { mail: handoff(), calendar: handoff(), chat: handoff(), projects: handoff(), contacts: handoff(), wiki: handoff() }

export function startIn<App extends IntentApp>(app: App, intent: Intents[App]): void {
  handoffs[app].leave(intent)
  const home = `/${app}`
  const path = currentPath()
  if (path !== home && !path.startsWith(`${home}/`)) router.visit(home)
}

export function useIntent<App extends IntentApp>(app: App, receive: (intent: Intents[App]) => void): void {
  const { take, useWaiting } = handoffs[app]
  const waiting = useWaiting()
  useLoadOnChange(waiting ? 'waiting' : 'none', () => {
    const intent = take()
    if (intent !== null) receive(intent)
  })
}
