import { text } from '@a-cloud/ui/surface'
import { useEffect, useMemo, useRef, useState } from 'react'
import { choose } from '../core/menu.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { measurer } from '../draw/measure.ts'
import { opensOf } from '../model/check.ts'
import { listen } from '../tools/keys.ts'
import { more } from '../tools/menus.ts'
import { built, isTemplate, type Template } from '../tools/templates.ts'
import { out, wayOf } from '../out/out.ts'
import { whenFirst } from '../tools/first.ts'
import type { Session } from '../tools/session.ts'
import { Chosen } from './Chosen.tsx'
import { Cheers } from './Cheers.tsx'
import { Links } from './Links.tsx'
import { MeetingBar } from './Meeting.tsx'
import { Notices } from './Notices.tsx'
import { Outline } from './Outline.tsx'
import { People } from './People.tsx'
import { Pins } from './Pins.tsx'
import { Search } from './Search.tsx'
import { Showing } from './Showing.tsx'
import { Tools } from './Tools.tsx'
import { Votes } from './Votes.tsx'
import { Writing } from './Writing.tsx'
import { Zoom } from './Zoom.tsx'

const PICTURES = 'image/png,image/jpeg,image/webp,image/gif,image/svg+xml,image/avif,.excalidraw'

function useBar(session: Session): void {
  const { editor, room, area } = session
  useEffect(() => {
    let last = ''
    const tell = (): void => {
      const { canUndo, canRedo, writes } = editor.state
      const { state, saved } = room.store.get()
      const isUnsent = !room.isQuiet
      const now = { undo: canUndo && writes, redo: canRedo && writes, writes, state, saved: isUnsent && saved === 'saved' ? 'waiting' : saved, losing: room.isLosing }
      const written = JSON.stringify(now)
      if (written === last) return
      last = written
      area.send('state', now)
    }
    const stops = [editor.store.subscribe(tell), room.store.subscribe(tell)]
    const timer = setInterval(tell, 500)
    tell()
    return () => {
      stops.forEach((stop) => stop())
      clearInterval(timer)
    }
  }, [session])
}

function useFirst({ area, board, room }: Session, lay: (name: Template) => void): void {
  useEffect(() => {
    const name = area.data.template
    if (!isTemplate(name)) return
    return whenFirst(room, board, (isEmpty) => {
      if (isEmpty) lay(name)
      area.send('laid')
    })
  }, [room])
}

function useLinking(session: Session): () => void {
  const say = useWords()
  return async () => {
    const { editor, area } = session
    const [thing] = editor.chosen
    if (!thing) return
    const ask = async (value: string, wrong?: string): Promise<void> => {
      const answer = await area.dialog({ title: say(['Link', 'Link']), confirm: say(['Apply', 'Übernehmen']), fields: { address: text(say(['Address', 'Adresse']), { value, example: 'https://', maxLength: 2000 }) }, ...(wrong ? { errors: { address: wrong } } : {}) })
      if (!answer) return
      const wanted = answer.values.address.trim()
      const link = opensOf(/^[\w-]+(\.[\w-]+)+/.test(wanted) ? `https://${wanted}` : wanted)
      if (wanted !== '' && !link) return ask(wanted, say(['Only addresses with https and mail addresses are possible', 'Möglich sind nur Adressen mit https und Mailadressen']))
      editor.patch([[thing.id, { link }]])
    }
    await ask(thing.link ?? '')
  }
}

export function Board({ session }: { session: Session }) {
  const say = useWords()
  const { editor, area, clip, pointer } = session
  const picker = useRef<HTMLInputElement>(null)
  const writes = useStore(editor.store, (state) => state.writes)
  const isEmpty = useStore(editor.store, () => session.board.size === 0)
  const [mode, setMode] = useState<'search' | 'show' | null>(null)
  const [isOver, setOver] = useState(false)
  const measure = useMemo(measurer, [])
  const link = useLinking(session)
  const doing = { comment: () => session.talk.beside(editor.chosen), link: () => void link(), picture: () => void out(session, 'png', editor.chosen) }
  const fromFiles = async (): Promise<void> => {
    const at = editor.middle()
    const file = await session.page.picked()
    if (file) await clip.files([file], at)
  }
  const template = (name: Template, isFirst = false): void => clip.lay(built(name, say), isFirst)
  useBar(session)
  useFirst(session, (name) => template(name, true))
  useEffect(
    () =>
      area.onMessage(({ type, data }) => {
        if (type !== 'run') return
        if (data === 'search') setMode('search')
        if (data === 'show' && session.board.all().some(({ kind }) => kind === 'frame')) setMode('show')
        else if (data === 'show') session.tell('frames')
      }),
    [session],
  )
  useEffect(() => {
    session.menu.open = (event) => {
      if (editor.state.chosen.size > 0 && editor.state.writes) void choose({ menu: area.menu, say, at: event, words: ['More', 'Mehr'] }, more(editor, doing))
    }
  })
  useEffect(() => {
    const stop = listen(session.desk, pointer, { comment: () => (session.talk.begin(editor.middle()), editor.used()), find: () => setMode('search'), print: () => void out(session, 'print') })
    const isWriting = (event: Event): boolean => event.target instanceof HTMLTextAreaElement || event.target instanceof HTMLInputElement
    const copy = (event: ClipboardEvent): void => void (!isWriting(event) && clip.copy(event, false))
    const cut = (event: ClipboardEvent): void => void (!isWriting(event) && clip.copy(event, true))
    const paste = (event: ClipboardEvent): void => void (!isWriting(event) && clip.paste(event))
    addEventListener('copy', copy)
    addEventListener('cut', cut)
    addEventListener('paste', paste)
    const run = area.onMessage(({ type, data }) => {
      if (type !== 'run') return
      if (data === 'undo') editor.undo()
      if (data === 'redo') editor.redo()
      const way = wayOf(data)
      if (way) void out(session, way)
    })
    return () => {
      stop()
      run()
      removeEventListener('copy', copy)
      removeEventListener('cut', cut)
      removeEventListener('paste', paste)
    }
  }, [session])
  useEffect(() => {
    const over = (event: DragEvent): void => {
      event.preventDefault()
      setOver(event.type === 'dragover' && editor.state.writes)
      if (event.type !== 'drop' || !event.dataTransfer || !editor.state.writes) return
      const { x, y, zoom } = session.stage.view
      void clip.files([...event.dataTransfer.files], { x: event.clientX / zoom + x, y: event.clientY / zoom + y })
    }
    const names = ['dragover', 'dragleave', 'drop'] as const
    names.forEach((name) => addEventListener(name, over))
    return () => names.forEach((name) => removeEventListener(name, over))
  }, [session])
  const leave = (): void => {
    setMode(null)
    document.querySelector<HTMLElement>('.stage')?.focus()
  }
  if (mode === 'show')
    return (
      <>
        <Links session={session} />
        <Showing session={session} onClose={leave} />
        <Cheers session={session} />
        <Notices session={session} />
      </>
    )
  return (
    <>
      <Writing session={session} measure={measure} />
      <Votes session={session} />
      <Links session={session} />
      <Pins session={session} />
      <Tools session={session} pictures={writes ? { files: () => void fromFiles(), device: () => picker.current?.click(), template } : null} />
      <Chosen session={session} doing={doing} />
      <People session={session} />
      <Cheers session={session} />
      <MeetingBar session={session} />
      {mode === 'search' ? <Search session={session} onClose={leave} /> : null}
      <Zoom session={session} />
      <Notices session={session} />
      {isEmpty && writes ? <p className="hint">{say(['This board is empty. Take a tool, or press twice to write.', 'Dieses Board ist leer. Nimm ein Werkzeug oder drücke zweimal, um zu schreiben.'])}</p> : null}
      {isOver ? <div className="landing" aria-hidden /> : null}
      <Outline session={session} />
      <input
        ref={picker}
        type="file"
        accept={PICTURES}
        multiple
        hidden
        onChange={(event) => {
          const files = [...(event.target.files ?? [])]
          event.target.value = ''
          void clip.files(files, editor.middle())
        }}
      />
    </>
  )
}
