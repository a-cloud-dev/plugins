import { EditorView } from '@codemirror/view'
import { useEffect, useRef } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { People } from '../ui/People.tsx'
import { useAround } from '../ui/around.ts'

export function Editor({ isHidden }: { isHidden: boolean }) {
  const { work, runner } = useAround()
  const say = useWords()
  const { isReady, active, isSuggesting } = useStore(work.seen)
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
  return (
    <section className="editor" hidden={isHidden} aria-label={path ?? say(['Text', 'Text'])}>
      <People />
      {isSuggesting && active !== null ? <p className="suggesting">{say(['What you type is a suggestion.', 'Was du schreibst, ist ein Vorschlag.'])}</p> : null}
      <div ref={place} className="code" hidden={!isReady || active === null} />
      {isReady && active === null ? <p className="quiet">{say(['Choose a file, or begin a new one.', 'Wähle eine Datei oder beginne eine neue.'])}</p> : null}
      {isReady ? null : <p className="quiet">{say(['Opening…', 'Wird geöffnet …'])}</p>}
    </section>
  )
}
