import { ArrowLeft, Check, CloudAlert, CloudUpload, Lock, Redo2, Undo2, type LucideIcon } from 'lucide-react'
import { useEffect, type ReactNode } from 'react'
import type { OpenFile } from '../core/file.ts'
import type { SaveState, Saving } from '../core/saving.ts'
import { useStore, type Store } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import { useHint, useHost } from './Control.tsx'
import { Logo } from './Logo.tsx'
import type { Action } from './ribbon.ts'

const STATES: Record<SaveState, { words: Words; icon: LucideIcon }> = {
  saved: { words: ['Saved', 'Gespeichert'], icon: Check },
  changed: { words: ['Not saved yet', 'Noch nicht gespeichert'], icon: CloudAlert },
  saving: { words: ['Saving…', 'Wird gespeichert …'], icon: CloudUpload },
  conflict: { words: ['Changed by someone else', 'Von jemand anderem geändert'], icon: CloudAlert },
  failed: { words: ['Not saved, trying again', 'Nicht gespeichert, neuer Versuch folgt'], icon: CloudAlert },
  locked: { words: ['Read only', 'Nur lesen'], icon: Lock },
}

function Quick({ action }: { action: Action }) {
  const host = useHost()
  const hint = useHint()
  const say = useWords()
  const Icon = action.icon
  return (
    <button type="button" className="control small" title={hint(action.id, action.words)} aria-label={say(action.words)} disabled={host.off(action.id)} onClick={() => host.run(action)}>
      {Icon ? <Icon size={16} strokeWidth={1.75} aria-hidden /> : null}
    </button>
  )
}

export const UNDO: Action = { id: 'edit.undo', words: ['Undo', 'Rückgängig'], icon: Undo2 }
export const REDO: Action = { id: 'edit.redo', words: ['Redo', 'Wiederholen'], icon: Redo2 }

export function TitleBar({ file, saving, onHome, onFile, children }: { file: OpenFile; saving: Saving; onHome: () => void; onFile: () => void; children?: ReactNode }) {
  const say = useWords()
  const { state } = useStore(saving.store, (held) => held)
  const { words, icon: Icon } = STATES[state]
  return (
    <header className="title">
      <button type="button" className="control small" title={say(['All files', 'Alle Dateien'])} aria-label={say(['All files', 'Alle Dateien'])} onClick={onHome}>
        <ArrowLeft size={16} aria-hidden />
      </button>
      <Logo kind={file.kind} />
      <Quick action={UNDO} />
      <Quick action={REDO} />
      <h1>
        <button type="button" title={say(['Rename, share, earlier versions, download', 'Umbenennen, teilen, frühere Fassungen, herunterladen'])} onClick={onFile}>
          {file.name}
        </button>
      </h1>
      <span className={`state ${state}`} role="status">
        <Icon size={14} aria-hidden />
        <span>{say(words)}</span>
      </span>
      {children}
    </header>
  )
}

export function Conflict({ saving }: { saving: Saving }) {
  const say = useWords()
  const { state } = useStore(saving.store, (held) => held)
  if (state !== 'conflict') return null
  return (
    <div className="notice" role="alert">
      <CloudAlert size={16} aria-hidden />
      <p>
        {say([
          'Someone else saved this file while you were editing. Your changes are still here, but they are not saved.',
          'Jemand anderes hat diese Datei gespeichert, während du daran gearbeitet hast. Deine Änderungen sind noch hier, aber nicht gespeichert.',
        ])}
      </p>
      <button type="button" className="filled" onClick={() => void saving.copy()}>
        {say(['Keep my version as a copy', 'Meine Fassung als Kopie behalten'])}
      </button>
    </div>
  )
}

export function Refused<State extends { refused: string | null }>({ store }: { store: Store<State> }) {
  const refused = useStore(store, (state) => state.refused)
  useEffect(() => {
    if (!refused) return
    const timer = setTimeout(() => store.set({ refused: null } as Partial<State>), 5000)
    return () => clearTimeout(timer)
  }, [refused, store])
  return refused ? (
    <div className="toast" role="status">
      {refused}
    </div>
  ) : null
}
