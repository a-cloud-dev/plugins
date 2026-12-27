import { useCallback, useEffect, useState, type KeyboardEvent } from 'react'
import { Draft } from '../core/drafts.ts'
import { useHost } from './host.ts'

export function useDraft(start: string, onKeep: Draft['onKeep'], whileTyping = false) {
  const { drafts } = useHost().session
  const [draft] = useState(() => new Draft(drafts, start, onKeep, whileTyping))
  const [text, setText] = useState(start)
  useEffect(() => void (draft.onKeep = onKeep))
  useEffect(() => drafts.hold(draft), [drafts, draft])
  const write = (words: string) => (draft.write(words), setText(words))
  const begin = useCallback((words: string) => (draft.begin(words), setText(words)), [draft])
  return { draft, text, write, begin, finish: draft.finish, drop: () => draft.drop() }
}

export function ownKeys(event: KeyboardEvent): void {
  if (!event.ctrlKey && !event.metaKey) event.stopPropagation()
}

export function endsWriting({ key, ctrlKey, metaKey }: KeyboardEvent): boolean {
  return key === 'Escape' || (key === 'Enter' && (ctrlKey || metaKey))
}
