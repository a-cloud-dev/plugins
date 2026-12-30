import { useRef, type RefObject } from 'react'
import { useLink, useMenu } from './context.ts'
import { format, formatsHere, type as typeIn, type Format } from './editor.ts'
import { NORMAL, writingEntries } from './entries.ts'
import { Icon, Tool, type IconName } from './icons.tsx'
import { keepFocus, writeIn } from './ready.ts'
import type { Writing } from './useWriting.ts'

const TEXT: [Format, IconName][] = [['bold', 'bold'], ['italic', 'italic'], ['strike', 'strike'], ['code', 'code'], ['bullet', 'bullet'], ['number', 'number'], ['quote', 'quote']]
export const NARROW = 600
type Field = RefObject<HTMLDivElement | null>

export const within = (field: Field, does: (node: HTMLElement) => void) => {
  const node = field.current
  if (!node) return
  if (document.activeElement !== node) writeIn(node)
  does(node)
}

type Props = { thread: string | null; field: Field; writing: Writing; asks: boolean; asPost: boolean; on: Format[]; onChange: (on: Format[]) => void; formats: boolean; isMarked: boolean; onFormats: () => void; large: boolean; onLarge: () => void; onSend: () => void }

function TextTools({ field, on, onChange }: Pick<Props, 'field' | 'on' | 'onChange'>) {
  const { t } = useLink()
  const press = (name: Format) => within(field, () => {
    format(name)
    onChange(formatsHere())
  })
  return (
    <div className="formats" role="toolbar" aria-label={t('write.formats')} onMouseDown={keepFocus}>
      {TEXT.map(([name, icon]) => <Tool key={name} icon={icon} label={t(`write.${name}`)} pressed={on.includes(name)} onPress={() => press(name)} />)}
    </div>
  )
}

function Adding({ thread, field, writing, asks, asPost, large, onLarge }: Pick<Props, 'thread' | 'field' | 'writing' | 'asks' | 'asPost' | 'large' | 'onLarge'>) {
  const { t, tell, emoji, data, begins } = useLink()
  const isSealed = data.encrypted || begins?.sealed === true
  const menu = useMenu()
  const input = useRef<HTMLInputElement>(null)
  const pick = async (at: Element) => {
    const sign = await emoji({ at })
    if (sign !== null) within(field, () => typeIn(`${sign} `))
  }
  const fromFiles = () => tell('fromFiles', thread ?? '')
  const choose = (id: string) => {
    if (id === 'files') fromFiles()
    else if (id === 'poll') tell('key', 'poll')
    else if (id === 'large') onLarge()
    else writing.setLevel(id === NORMAL ? '' : id)
  }
  return (
    <>
      {begins?.sealed ? null : <span className="attach"><input ref={input} type="file" multiple hidden onChange={(event) => { writing.chosen.add(event.target.files ?? []); event.target.value = '' }} /></span>}
      {begins?.sealed ? null : <Tool icon="attach" label={t('write.attach')} onPress={() => input.current?.click()} />}
      {isSealed ? null : <span className="wide"><Tool icon="folder" label={t('write.fromFiles')} onPress={fromFiles} /></span>}
      <Tool icon="smile" label={t('write.emoji')} opens onPress={(event) => void pick(event.currentTarget)} />
      <Tool icon="more" label={t('more')} opens onPress={(event) => void menu(t('more'), writingEntries({ isSealed, isNarrow: innerWidth < NARROW, asks: asks && !isSealed, asPost, isLarge: large, level: writing.level }, t), event.currentTarget, choose)} />
    </>
  )
}

export function WritingBar({ formats, isMarked, onFormats, onSend, ...rest }: Props) {
  const { t } = useLink()
  const isText = formats || isMarked
  return (
    <div className="bar">
      <Tool icon="format" label={t('write.formats')} pressed={isText} onPress={onFormats} />
      {isText ? <TextTools {...rest} /> : <Adding {...rest} />}
      <button type="button" className="send" aria-label={t('write.send')} title={t('write.send')} disabled={!rest.writing.isReady} onMouseDown={keepFocus} onClick={onSend}><Icon name="send" /></button>
    </div>
  )
}
