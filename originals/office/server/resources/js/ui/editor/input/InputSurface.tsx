import { useSyncExternalStore, type ClipboardEvent, type CompositionEvent, type FormEvent, type KeyboardEvent, type RefObject } from 'react'
import { useSelectionMarker } from '@/ui/hooks/useSelectionMarker'
import type { CaretBox } from '../engine/types'
import type { InputController } from './inputController'

type Props = {
  controller: InputController
  label: string
  readOnly: boolean
  caret: CaretBox | null
  selected: boolean
  version: number
  left: number
  top: number
  css: number
  onPalette: () => void
  inputRef: RefObject<HTMLTextAreaElement | null>
}

function clear(target: HTMLTextAreaElement): void {
  target.value = ''
}

export function InputSurface({ controller, label, readOnly, caret, selected, version, left, top, css, onPalette, inputRef }: Props) {
  const preedit = useSyncExternalStore(controller.subscribe, controller.preedit)
  useSelectionMarker(inputRef, selected, version)
  const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    const outcome = controller.keyDown({ key: event.key, ctrlKey: event.ctrlKey, metaKey: event.metaKey, shiftKey: event.shiftKey, altKey: event.altKey, isComposing: event.nativeEvent.isComposing, keyCode: event.nativeEvent.keyCode })
    if (outcome === 'ignored') return
    event.preventDefault()
    if (outcome === 'palette') onPalette()
  }
  const onInput = (event: FormEvent<HTMLTextAreaElement>) => {
    controller.input(event.currentTarget.value)
    if (!controller.isComposing()) clear(event.currentTarget)
  }
  const onCompositionEnd = (event: CompositionEvent<HTMLTextAreaElement>) => {
    controller.compositionEnd(event.data)
    clear(event.currentTarget)
  }
  const onClipboard = (event: ClipboardEvent<HTMLTextAreaElement>, cut: boolean) => {
    event.preventDefault()
    const payload = cut ? controller.cut() : controller.copy()
    if (!payload) return
    event.clipboardData.setData('text/plain', payload.text)
    if (payload.html) event.clipboardData.setData('text/html', payload.html)
  }
  const placed = caret ? { left: left + caret.x * css, top: top + caret.top * css } : { left, top }
  return (
    <>
      <textarea
        ref={inputRef}
        data-testid="engine-input"
        role="textbox"
        aria-multiline
        aria-label={label}
        aria-readonly={readOnly}
        readOnly={readOnly}
        autoCapitalize="off"
        autoCorrect="off"
        spellCheck={false}
        rows={1}
        className="absolute size-px resize-none overflow-hidden border-0 p-0 opacity-0 outline-none"
        style={placed}
        onKeyDown={onKeyDown}
        onBeforeInput={(event) => {
          if (controller.beforeInput(event.nativeEvent.inputType)) event.preventDefault()
        }}
        onInput={onInput}
        onCompositionStart={() => controller.compositionStart()}
        onCompositionUpdate={(event) => controller.compositionUpdate(event.data)}
        onCompositionEnd={onCompositionEnd}
        onCopy={(event) => onClipboard(event, false)}
        onCut={(event) => onClipboard(event, true)}
        onPaste={(event) => {
          event.preventDefault()
          controller.paste({ text: event.clipboardData.getData('text/plain'), html: event.clipboardData.getData('text/html') || null })
        }}
      />
      {preedit && caret ? (
        <span data-testid="engine-preedit" className="pointer-events-none absolute z-10 bg-background whitespace-pre text-foreground underline decoration-primary" style={{ ...placed, lineHeight: `${caret.height * css}px`, fontSize: caret.height * css * 0.75 }}>
          {preedit}
        </span>
      ) : null}
    </>
  )
}
