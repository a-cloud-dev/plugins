import { useCallback, useMemo, useState, type KeyboardEvent, type RefObject } from 'react'
import type { Params, Session } from '../core/session.ts'
import { askForm, isAskable, type AskAny } from '../ui/asking.ts'
import { useWords } from '../core/words.ts'
import type { FormSpec } from '../ui/FormDialog.tsx'
import type { Action, Host } from '../ui/ribbon.ts'
import type { App, Key, Parts } from './app.ts'
import { hasStep, isStep } from './history.ts'

const NATIVE = ['copy', 'cut', 'paste']
const READING = ['learn', 'copy', 'file', 'print', 'openLink']
const COMMON: readonly Key[] = [
  { key: 'p', id: 'ui.print' },
  { key: 'f2', id: 'ui.print' },
  { key: 's', id: 'ui.save' },
]
const FIXED: Readonly<Record<string, string>> = { print: 'Mod+P', copy: 'Mod+C', cut: 'Mod+X', paste: 'Mod+V' }

const drawn = () => new Promise((done) => setTimeout(done))
const shown = ({ key, alt, shift, plain }: Key): string => [!plain && 'Mod', shift && 'Shift', alt && 'Alt', key.toUpperCase()].filter(Boolean).join('+')

type Held<S extends Session> = {
  app: App<S>
  session: S
  readOnly: boolean
  latest: RefObject<Parts | null>
  field: RefObject<HTMLTextAreaElement | null>
  dialog: AskAny
  back: () => void
  common: Readonly<Record<string, (params: Params) => void>>
}

export function useActions<S extends Session>({ app, session, readOnly, latest, field, dialog, back, common }: Held<S>) {
  const say = useWords()
  const [form, setForm] = useState<FormSpec | null>(null)
  const [asking, setAsking] = useState(false)
  const show = useCallback(
    async (spec: FormSpec) => {
      if (!isAskable(spec)) return setForm(spec)
      setAsking(true)
      const instead = await askForm(dialog, say, spec).finally(() => setAsking(false))
      if (instead) return setForm(instead)
      back()
    },
    [dialog, say, back],
  )
  const open = useCallback(
    async (name: string, params: Params = {}) => {
      const parts = latest.current
      if (!parts) return
      const own = parts.own[name]
      if (own) return own(params)
      const wide = common[name]
      if (wide) return wide(params)
      const before = session.store.get()
      await session.settled()
      if (session.store.get() !== before) await drawn()
      const made = await (latest.current ?? parts).form(name, params)
      if (made) await show(made)
    },
    [latest, common, session, show],
  )
  const run = useCallback(
    (action: Action) => {
      const name = action.id.startsWith('ui.') ? action.id.slice(3) : null
      if (name && NATIVE.includes(name)) {
        field.current?.focus()
        document.execCommand(name)
        return
      }
      if (name) {
        field.current?.focus({ preventScroll: true })
        return void open(name, action.params)
      }
      const focus = () => field.current?.focus({ preventScroll: true })
      const done = session.run(action.id, action.params)
      focus()
      void done.then(() => document.activeElement === document.body && focus())
    },
    [session, open, field],
  )
  const closed = useCallback((id: string) => {
    const changes = () => {
      if (id.startsWith('ui.')) return !app.reading.has(id.slice(3)) && !READING.includes(id.slice(3))
      return isStep(id) || session.commands.get(id)?.changes === true
    }
    return readOnly && changes()
  }, [app, session, readOnly])
  const host = useMemo<Host>(() => {
    const own = new Map(app.keys.filter(({ lang }) => !lang).map((key) => [key.id, shown(key)]))
    return {
      run,
      back: () => field.current?.focus({ preventScroll: true }),
      off: (id) => id !== '' && (id === 'ui.nothing' || closed(id) || session.store.get().disabled.has(id) || (isStep(id) && !hasStep(session.store.get().view, id))),
      keys: (id) => own.get(id) ?? (id.startsWith('ui.') ? FIXED[id.slice(3)] : null) ?? session.commands.get(app.shortcuts[id] ?? id)?.shortcut ?? null,
    }
  }, [app, run, session, closed, field])
  const press = (event: KeyboardEvent) => {
    if ((event.target as Element).closest('.show')) return
    const held = event.ctrlKey || event.metaKey
    const found = [...app.keys, ...COMMON].find(({ key, lang, alt = false, shift = false, plain = false }) => (!lang || document.documentElement.lang.startsWith(lang)) && held !== plain && key === event.key.toLowerCase() && alt === event.altKey && shift === event.shiftKey)
    if (!found || closed(found.id)) return
    event.preventDefault()
    event.stopPropagation()
    run({ id: found.id, words: ['', ''] })
  }
  return { form, isAsking: asking || form !== null, show, closeForm: () => setForm(null), open, run, host, press }
}
