import { ArrowLeft, Check, CloudAlert, CloudUpload, Lock, MessageSquare, Redo2, Undo2, UserPlus, type LucideIcon } from 'lucide-react'
import type { OpenFile } from '../core/file.ts'
import type { SaveState, Saving } from '../core/saving.ts'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import { useHint, useHost } from './Control.tsx'
import { Logo } from './Logo.tsx'
import type { Action, Tab } from './ribbon.ts'
import { Search } from './Search.tsx'

const STATES: Record<SaveState, { words: Words; icon: LucideIcon }> = {
  saved: { words: ['Saved', 'Gespeichert'], icon: Check },
  changed: { words: ['Not saved yet', 'Noch nicht gespeichert'], icon: CloudAlert },
  saving: { words: ['Saving…', 'Wird gespeichert …'], icon: CloudUpload },
  conflict: { words: ['Changed by someone else', 'Von jemand anderem geändert'], icon: CloudAlert },
  held: { words: ['Not saved', 'Nicht gespeichert'], icon: CloudAlert },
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

type Props = { file: OpenFile; saving: Saving; tabs: readonly Tab[]; comments: boolean; onHome: () => void; onFile: () => void; onComments: () => void; onSearched: () => void }

export function Head({ file, saving, tabs, comments, onHome, onFile, onComments, onSearched }: Props) {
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
      <Search tabs={tabs} onDone={onSearched} />
      <button type="button" className="aside" title={say(['Comments', 'Kommentare'])} aria-pressed={comments} onClick={onComments}>
        <MessageSquare size={16} aria-hidden />
        <span>{say(['Comments', 'Kommentare'])}</span>
      </button>
      <button type="button" className="aside" title={say(['Share, rename, earlier versions, download', 'Teilen, umbenennen, frühere Fassungen, herunterladen'])} onClick={onFile}>
        <UserPlus size={16} aria-hidden />
        <span>{say(['Share', 'Teilen'])}</span>
      </button>
    </header>
  )
}
