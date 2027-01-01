import { EditorView } from '@codemirror/view'
import { useEffect, useRef, type ClipboardEvent, type DragEvent } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { People } from '../ui/People.tsx'
import { useAround } from '../ui/around.ts'
import { droppedIn, pastedIn, pasteProse, pasteTable, type Pasting } from '../ui/pasting.ts'

export function Editor({ isHidden, pasting }: { isHidden: boolean; pasting: Pasting }) {
  const around = useAround()
  const { work, runner } = around
  const say = useWords()
  const { isReady, active, isSuggesting, isRich } = useStore(work.seen)
  const { turn } = useStore(runner.state)
  const place = useRef<HTMLDivElement>(null)
  useEffect(() => {
    if (!place.current) return
    const view = new EditorView({
      parent: place.current,
      dispatchTransactions: (transactions, target) => {
        if (work.isClosed && transactions.some(({ docChanged }) => docChanged)) return
        target.update(transactions)
        work.heard(transactions)
      },
    })
    work.attach(view)
    return () => {
      work.attach(null)
      view.destroy()
    }
  }, [work])
  useEffect(() => runner.mark(), [runner, turn, active])
  const path = work.entry(active)?.path
  const taken = (event: ClipboardEvent | DragEvent, files: readonly File[]) => {
    if (!pasting.take(files)) return
    event.preventDefault()
    event.stopPropagation()
  }
  const paste = (event: ClipboardEvent) => {
    const { target } = event
    const isInField = target instanceof Element && target.closest('.rich-table') !== null
    const html = event.clipboardData.getData('text/html')
    const { editor } = work
    if (!isInField && editor && (pasteTable(editor, path ?? '', html) || (isRich && pasteProse(around, editor, path ?? '', html)))) {
      event.preventDefault()
      return event.stopPropagation()
    }
    taken(event, pastedIn(event.clipboardData, new Date()))
  }
  const drop = (event: DragEvent) => {
    const files = droppedIn(event.dataTransfer)
    const at = work.editor?.posAtCoords({ x: event.clientX, y: event.clientY }) ?? null
    if (files.length > 0 && at !== null) work.editor?.dispatch({ selection: { anchor: at } })
    taken(event, files)
  }
  return (
    <section className="editor" hidden={isHidden} aria-label={path ?? say(['Text', 'Text'])}>
      <People />
      {isSuggesting && active !== null ? <p className="suggesting">{say(['What you type is a suggestion.', 'Was du schreibst, ist ein Vorschlag.'])}</p> : null}
      <div ref={place} className="code" hidden={!isReady || active === null} onPasteCapture={paste} onDropCapture={drop} />
      {isReady && active === null ? <p className="quiet">{say(['Choose a file, or begin a new one.', 'Wähle eine Datei oder beginne eine neue.'])}</p> : null}
      {isReady ? null : <p className="quiet">{say(['Opening…', 'Wird geöffnet …'])}</p>}
    </section>
  )
}
