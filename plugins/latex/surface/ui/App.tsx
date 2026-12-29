import { useEffect, useMemo, useState } from 'react'
import { redo, undo } from '@codemirror/commands'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import { Editor } from '../editor/Editor.tsx'
import { View } from '../pdf/View.tsx'
import { useAround, type Pane, type Side } from './around.ts'
import { Divider } from './Divider.tsx'
import { Filing } from './filing.ts'
import { Finder } from './Finder.tsx'
import { Outline } from './Outline.tsx'
import { Problems, type Shown } from './Problems.tsx'
import { Remarks } from './Remarks.tsx'
import { Tree } from './Tree.tsx'

const PANES: { id: Pane; words: Words }[] = [
  { id: 'files', words: ['Files', 'Dateien'] },
  { id: 'text', words: ['Text', 'Text'] },
  { id: 'page', words: ['Page', 'Seite'] },
  { id: 'remarks', words: ['Comments', 'Kommentare'] },
]

function useBar(): void {
  const { work, runner } = useAround()
  const { saving, isLosing, canUndo, canRedo } = useStore(work.seen)
  const { isBusy, isAuto, isDraft } = useStore(runner.state)
  useEffect(() => work.surface.send('bar', { state: saving, losing: isLosing, undo: canUndo, redo: canRedo, busy: isBusy, auto: isAuto, draft: isDraft }), [work, saving, isLosing, canUndo, canRedo, isBusy, isAuto, isDraft])
}

function useKeys(find: () => void): void {
  const { runner } = useAround()
  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.altKey) return
      const isTypeset = event.key === 'Enter' || (event.key === 's' && !event.shiftKey)
      const isFind = event.shiftKey && event.key.toLowerCase() === 'f'
      const isWriting = event.target instanceof Element && event.target.closest('.composer') !== null
      if ((!isTypeset && !isFind) || (isTypeset && isWriting)) return
      event.preventDefault()
      event.stopPropagation()
      if (isFind) find()
      else void runner.run()
    }
    addEventListener('keydown', press, true)
    return () => removeEventListener('keydown', press, true)
  }, [runner, find])
}

export function App() {
  const around = useAround()
  const { work, runner } = around
  const say = useWords()
  const filing = useMemo(() => new Filing(around), [around])
  const [side, setSide] = useState<Side>('files')
  const [pane, setPane] = useState<Pane>('text')
  const [shown, setShown] = useState<Shown>(null)
  const [sought, setSought] = useState('')
  const find = useMemo(
    () => (words = '') => {
      setSought(words)
      setSide('find')
      setPane('files')
    },
    [],
  )
  useBar()
  useKeys(useMemo(() => () => find(), [find]))
  useEffect(() => {
    const change = (command: typeof undo) => work.editor && command(work.editor)
    const actions: Record<string, () => void> = {
      typeset: () => void runner.run(),
      fresh: () => void runner.run(true),
      stop: () => runner.stop(),
      undo: () => void change(undo),
      redo: () => void change(redo),
      files: () => setSide((before) => (before === 'files' ? null : 'files')),
      find: () => find(),
      remarks: () => (setSide((before) => (before === 'remarks' ? 'files' : 'remarks')), setPane('remarks')),
      log: () => setShown((before) => (before === 'log' ? null : 'log')),
      auto: () => runner.state.change({ isAuto: !runner.state.get().isAuto }),
      draft: () => (runner.state.change({ isDraft: !runner.state.get().isDraft }), void runner.run()),
    }
    return work.surface.onMessage(({ type, data }) => {
      if (type === 'run') actions[String(data)]?.()
      if (type === 'find') find(String(data))
    })
  }, [work, runner, find])
  useEffect(() => work.talk.onWanted(() => (setSide('remarks'), setPane('remarks'))), [work])
  const toText = () => setPane('text')
  const turnTo = (id: Pane) => {
    if (id === 'page') return look()
    if (id !== 'text') setSide(id)
    setPane(id)
  }
  const look = () => (setPane('page'), void runner.show())
  return (
    <div className="desk" data-pane={pane} data-side={side ?? 'none'}>
      <nav className="panes" aria-label={say(['Parts', 'Bereiche'])}>
        {PANES.map(({ id, words }) => (
          <button key={id} type="button" className="ac-chip" aria-pressed={pane === id} onClick={() => turnTo(id)}>
            {say(words)}
          </button>
        ))}
      </nav>
      <aside className="side">
        {side === 'remarks' ? (
          <Remarks onClose={() => (setSide('files'), setPane('text'), work.focus())} onOpen={toText} />
        ) : side === 'find' ? (
          <Finder given={sought} onClose={() => (setSide('files'), work.focus())} onOpen={toText} />
        ) : (
          <>
            <Tree filing={filing} onOpen={toText} />
            <Outline onOpen={toText} />
          </>
        )}
      </aside>
      <Divider name="--side" words={['Width of the files', 'Breite der Dateien']} start={240} least={160} />
      <div className="writing">
        <Editor />
        <Problems shown={shown} onShow={setShown} onOpen={toText} />
      </div>
      <Divider name="--view" words={['Width of the pages', 'Breite der Seiten']} start={0} least={240} isBehind />
      <View onDownload={() => void filing.pdf()} />
    </div>
  )
}
