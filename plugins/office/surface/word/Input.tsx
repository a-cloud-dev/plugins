import { useRef, useState, type ClipboardEvent, type KeyboardEvent, type RefObject } from 'react'
import { insertPicture } from './files.ts'
import type { WordSession } from './session.ts'

type Props = {
  session: WordSession
  label: string
  readOnly: boolean
  left: number
  top: number
  height: number
  field: RefObject<HTMLTextAreaElement | null>
}

const BEFORE: Record<string, string> = {
  deleteContentBackward: 'text.backspace',
  deleteContentForward: 'text.delete',
  deleteWordBackward: 'text.deleteWordBack',
  insertParagraph: 'text.newParagraph',
}
const NATIVE = new Set(['edit.copy', 'edit.cut', 'edit.paste'])

function useTyping(session: WordSession, readOnly: boolean) {
  const composing = useRef(false)
  const [preedit, setPreedit] = useState('')
  const keyDown = (event: KeyboardEvent) => {
    if (composing.current || event.nativeEvent.isComposing || event.keyCode === 229) return
    const found = session.keys.find(event.nativeEvent)
    if (!found || NATIVE.has(found.id)) return
    event.preventDefault()
    if (readOnly && session.commands.get(found.id)?.changes) return
    void session.run(found.id, found.params)
  }
  return { composing, preedit, setPreedit, keyDown }
}

function useClipboard(session: WordSession, readOnly: boolean) {
  const copied = useRef<{ text: string; html: string } | null>(null)
  const prepare = async () => {
    if (session.store.get().view.empty) return void (copied.current = null)
    copied.current = await session.engine.call('copied')
  }
  const put = (event: ClipboardEvent, cut: boolean) => {
    event.preventDefault()
    if (!copied.current || session.store.get().view.empty) return
    event.clipboardData.setData('text/plain', copied.current.text)
    if (copied.current.html) event.clipboardData.setData('text/html', copied.current.html)
    if (cut && !readOnly) void session.run('edit.cut')
  }
  const paste = (event: ClipboardEvent) => {
    event.preventDefault()
    if (readOnly) return
    const picture = [...event.clipboardData.files].find((file) => file.type.startsWith('image/'))
    const text = event.clipboardData.getData('text/plain')
    const html = event.clipboardData.getData('text/html')
    if (text || html) void session.run('edit.paste', { text, ...(html ? { html } : {}) })
    else if (picture) void insertPicture(session, picture)
  }
  return { prepare, put, paste }
}

export function Input({ session, label, readOnly, left, top, height, field }: Props) {
  const { composing, preedit, setPreedit, keyDown } = useTyping(session, readOnly)
  const { prepare, put, paste } = useClipboard(session, readOnly)
  return (
    <>
      <textarea
        ref={field}
        className="typing"
        aria-label={label}
        aria-multiline
        readOnly={readOnly}
        autoCapitalize="off"
        autoCorrect="off"
        spellCheck={false}
        rows={1}
        style={{ left, top, height }}
        onKeyDown={(event) => {
          if (event.key === 'Control' || event.key === 'Meta') void prepare()
          keyDown(event)
        }}
        onBeforeInput={(event) => {
          const id = BEFORE[(event.nativeEvent as unknown as InputEvent).inputType]
          if (!id || composing.current || readOnly) return
          event.preventDefault()
          void session.run(id)
        }}
        onInput={(event) => {
          if (composing.current) return
          if (event.currentTarget.value && !readOnly) session.type(event.currentTarget.value)
          event.currentTarget.value = ''
        }}
        onCompositionStart={() => (composing.current = true)}
        onCompositionUpdate={(event) => setPreedit(event.data)}
        onCompositionEnd={(event) => {
          composing.current = false
          setPreedit('')
          if (event.data && !readOnly) session.type(event.data)
          event.currentTarget.value = ''
        }}
        onCopy={(event) => put(event, false)}
        onCut={(event) => put(event, true)}
        onPaste={paste}
      />
      {preedit ? (
        <span className="preedit" style={{ left, top, lineHeight: `${height}px`, fontSize: height * 0.75 }}>
          {preedit}
        </span>
      ) : null}
    </>
  )
}
