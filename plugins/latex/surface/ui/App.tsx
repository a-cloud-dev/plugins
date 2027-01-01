import { useEffect, useMemo, useState } from 'react'
import { redo, undo } from '@codemirror/commands'
import { isRecord, text } from '../core/fields.ts'
import { isHidden } from '../core/linked.ts'
import { landed } from '../core/landing.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { Editor } from '../editor/Editor.tsx'
import { isVim } from '../editor/vim.ts'
import { isSpelling } from '../editor/spelling.ts'
import { View } from '../pdf/View.tsx'
import { useAround, type Pane, type Side } from './around.ts'
import { Compared } from './Compared.tsx'
import { Divider } from './Divider.tsx'
import { Filing } from './filing.ts'
import { Finder } from './Finder.tsx'
import { History, type Looked } from './History.tsx'
import { Pages, PACKAGE } from './Pages.tsx'
import { Pasting } from './pasting.ts'
import { Outline } from './Outline.tsx'
import { Problems, type Shown } from './Problems.tsx'
import { Sources } from './Sources.tsx'
import { Remarks } from './Remarks.tsx'
import { Letters } from './size.ts'
import { Symbols } from './Symbols.tsx'
import { Tools } from './tools.ts'
import { Tree } from './Tree.tsx'

const PANES: Pane[] = ['files', 'text', 'page', 'remarks']

function useBar(letters: Letters): void {
  const { work, runner } = useAround()
  const { saving, isLosing, canUndo, canRedo, isSuggesting, isRich } = useStore(work.seen)
  const { isBusy, isAuto, isDraft, isHalting, isChecking } = useStore(runner.state)
  const size = useStore(letters.at)
  const spells = useStore(isSpelling)
  const hasVim = useStore(isVim)
  useEffect(() => work.surface.send('bar', { letters: size, spelling: spells, vim: hasVim, state: saving, losing: isLosing, undo: canUndo, redo: canRedo, busy: isBusy, auto: isAuto, draft: isDraft, halt: isHalting, check: isChecking, suggesting: isSuggesting, rich: isRich }), [work, isRich, isSuggesting, saving, isLosing, canUndo, canRedo, isBusy, isAuto, isDraft, isHalting, isChecking, size, spells, hasVim])
}

function useLanding(): void {
  const { work } = useAround()
  const { goal, isReady } = useStore(work.seen)
  useEffect(() => void (isReady && goal && landed(work, goal)), [work, goal, isReady])
}

function useReturn(): void {
  const { work } = useAround()
  const isWaiting = useStore(work.seen).entries.some(isHidden)
  useEffect(() => {
    if (!isWaiting) return undefined
    const back = () => document.visibilityState === 'visible' && work.surface.send('linked', '')
    document.addEventListener('visibilitychange', back)
    return () => document.removeEventListener('visibilitychange', back)
  }, [work, isWaiting])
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
  const filing = useMemo(() => new Filing(around), [around])
  const letters = useMemo(() => new Letters(around.work.surface, () => around.work.editor?.requestMeasure()), [around])
  useBar(letters)
  return around.work.seen.get().isPages ? <Pages filing={filing} /> : <Desk filing={filing} letters={letters} />
}

function Desk({ filing, letters }: { filing: Filing; letters: Letters }) {
  const around = useAround()
  const { work, runner, tell } = around
  const say = useWords()
  const pasting = useMemo(() => new Pasting(around), [around])
  const tools = useMemo(() => new Tools(around), [around])
  const { active } = useStore(work.seen)
  const isList = /\.bib$/i.test(work.entry(active)?.path ?? '')
  const [side, setSide] = useState<Side>('files')
  const [pane, setPane] = useState<Pane>('text')
  const [shown, setShown] = useState<Shown>(null)
  const [looked, setLooked] = useState<Looked | null>(null)
  const [sought, setSought] = useState('')
  const find = useMemo(
    () => (words = '') => {
      setSought(words)
      setSide('find')
      setPane('files')
    },
    [],
  )
  useKeys(useMemo(() => () => find(), [find]))
  useEffect(() => work.surface.send('pane', pane), [work, pane])
  useEffect(() => {
    const turnTo = (id: Pane) => {
      if (id === 'text') setLooked(null)
      if (id === 'page') void runner.show()
      if (id === 'files' || id === 'remarks') setSide(id)
      setPane(id)
    }
    const change = (command: typeof undo) => work.editor && command(work.editor)
    const actions: Record<string, () => void> = {
      typeset: () => void runner.run(),
      fresh: () => void runner.run(true),
      stop: () => runner.stop(),
      undo: () => void change(undo),
      redo: () => void change(redo),
      files: () => setSide((before) => (before === 'files' ? null : 'files')),
      find: () => find(),
      past: () => (setSide('past'), setPane('files')),
      symbols: () => (setSide((before) => (before === 'symbols' ? 'files' : 'symbols')), setPane('files')),
      remarks: () => (setSide((before) => (before === 'remarks' ? 'files' : 'remarks')), setPane('remarks')),
      auto: () => runner.turn('isAuto'),
      rich: () => (work.turnRich(), work.focus(), tools.tellHere()),
      keep: () => void filing.keep(),
      count: () => void tools.run('count', ''),
      suggest: () => void work.proposing.turn(),
      draft: () => runner.turn('isDraft'),
      halt: () => runner.turn('isHalting'),
      check: () => runner.turn('isChecking'),
      spelling: letters.spell,
      vim: letters.vim,
    }
    return work.surface.onMessage(({ type, data }) => {
      if (type === 'run') actions[String(data)]?.()
      if (type === 'do' && isRecord(data)) data.id === 'letters' ? letters.turn(Number(data.value)) : void tools.run(text(data.id), text(data.value))
      if (type === 'find') find(String(data))
      if (type === 'pane') turnTo(PANES.find((one) => one === data) ?? 'text')
    })
  }, [work, runner, find, tools, filing, letters])
  useEffect(() => work.onMoved(tools.tellHere), [work, tools])
  useEffect(() => work.talk.onWanted(() => (setSide('remarks'), setPane('remarks'))), [work])
  useLanding()
  useReturn()
  const toText = () => setPane('text')
  return (
    <div className="desk" data-pane={pane} data-side={side ?? 'none'}>
      <aside className="side">
        {side === 'past' ? (
          <History looked={looked} onLook={setLooked} onOpen={toText} onClose={() => (setLooked(null), setSide('files'), work.focus())} />
        ) : side === 'remarks' ? (
          <Remarks onClose={() => (setSide('files'), setPane('text'), work.focus())} onOpen={toText} />
        ) : side === 'symbols' ? (
          <Symbols onClose={() => (setSide('files'), setPane('text'), work.focus())} onPut={toText} />
        ) : side === 'find' ? (
          <Finder given={sought} onClose={() => (setSide('files'), work.focus())} onOpen={toText} />
        ) : (
          <>
            <Tree filing={filing} onOpen={toText} onFind={() => find()} />
            {isList ? <Sources onOpen={toText} /> : <Outline onOpen={toText} onCount={() => void tools.run('count', '')} />}
          </>
        )}
      </aside>
      <Divider name="--side" words={['Width of the files', 'Breite der Dateien']} start={240} least={160} />
      <div className="writing">
        {looked && side === 'past' ? <Compared looked={looked} /> : null}
        <Editor isHidden={looked !== null && side === 'past'} pasting={pasting} />
        <Problems shown={shown} onShow={setShown} onOpen={toText} />
      </div>
      <Divider name="--view" words={['Width of the pages', 'Breite der Seiten']} start={0} least={240} isBehind />
      <View onDownload={() => void filing.pdf()} onKeep={() => work.surface.send('keep')} onApart={() => work.surface.send('apart')} onShow={() => void runner.show()} onPlace={(...at) => void runner.line(...at).then((isFound) => isFound || tell(say(PACKAGE)))} />
    </div>
  )
}
