import { useCallback, useMemo, useRef, useState } from 'react'
import type { FormSpec } from '../ui/FormDialog.tsx'
import type { Action, Host } from '../ui/ribbon.ts'
import { DIALOGS } from './dialogs/index.ts'
import { base64, choosePictures, insertPicture } from './files.ts'
import type { FrameState, Model, Pane } from './model.ts'
import type { Params, WordSession } from './session.ts'

const PANES: readonly string[] = ['find', 'replace', 'comments', 'changes', 'spelling']
const READING: ReadonlySet<string> = new Set(['copy', 'find', 'comments', 'changes', 'navigation', 'ruler', 'zoom', 'wordCount', 'file', 'print'])
const NATIVE = ['copy', 'cut', 'paste']
const SHORTCUTS: Record<string, string> = { find: 'edit.findReplace', replace: 'edit.findReplace', link: 'insert.link', copy: 'edit.copy', cut: 'edit.cut', paste: 'edit.paste', bookmark: 'insert.bookmark', print: 'file.print' }
const FIXED: Record<string, string> = { find: 'Mod+F', replace: 'Mod+H', newComment: 'Mod+Alt+M', print: 'Mod+P', wordCount: 'Mod+Shift+G' }

export const WINDOW_KEYS: readonly { key: string; alt?: boolean; shift?: boolean; id: string }[] = [
  { key: 'f', id: 'ui.find' },
  { key: 'h', id: 'ui.replace' },
  { key: 'p', id: 'ui.print' },
  { key: 'k', id: 'ui.link' },
  { key: 'm', alt: true, id: 'ui.newComment' },
  { key: 'g', shift: true, id: 'ui.wordCount' },
  { key: 's', id: 'ui.save' },
]

type Held = { session: WordSession; readOnly: boolean; latest: { current: Model | null }; setFrame: (change: Partial<FrameState>) => void; save: () => void; print: () => void }

export function useActions({ session, readOnly, latest, setFrame, save, print }: Held) {
  const [form, setForm] = useState<FormSpec | null>(null)
  const [file, setFile] = useState(false)
  const field = useRef<HTMLTextAreaElement>(null)
  const open = useCallback(
    async (name: string, params: Params = {}) => {
      const model = latest.current
      if (!model) return
      const { frame } = model
      if (PANES.includes(name)) return setFrame({ pane: frame.pane === name && !params.open ? null : (name as Pane) })
      if (name === 'navigation' || name === 'ruler') return setFrame({ [name]: !frame[name] })
      if (name === 'zoom') return setFrame(params.fit ? { fit: params.fit as 'width' | 'page' } : { zoom: Number(params.value), fit: null })
      if (name === 'file') return setFile(true)
      if (name === 'print') return print()
      if (name === 'save') return save()
      if (name === 'picture') return choosePictures((files) => files.forEach((picture) => void insertPicture(session, picture)))
      if (name === 'changePicture') return choosePictures(([picture]) => picture && void base64(picture).then((data) => session.run('picture.change', { data })))
      const make = DIALOGS[name]
      if (make) setForm(await make(model))
    },
    [session, latest, setFrame, save, print],
  )
  const run = useCallback(
    (action: Action) => {
      const name = action.id.startsWith('ui.') ? action.id.slice(3) : null
      if (name && NATIVE.includes(name)) {
        field.current?.focus()
        document.execCommand(name)
        return
      }
      if (name) return void open(name, action.params)
      void session.run(action.id, action.params).then(() => field.current?.focus({ preventScroll: true }))
    },
    [session, open],
  )
  const host = useMemo<Host>(() => {
    const changes = (id: string) => (id.startsWith('ui.') ? !READING.has(id.slice(3)) : id === 'edit.undo' || id === 'edit.redo' || session.commands.get(id)?.changes === true)
    return {
      run,
      off: (id) => id !== '' && ((readOnly && changes(id)) || (latest.current?.state.disabled.has(id) ?? false)),
      keys: (id) => (id.startsWith('ui.') ? (FIXED[id.slice(3)] ?? session.commands.get(SHORTCUTS[id.slice(3)] ?? '')?.shortcut) : session.commands.get(id)?.shortcut) || null,
    }
  }, [run, session, readOnly, latest])
  return { form, setForm, file, setFile, field, open, run, host }
}
