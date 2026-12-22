import type { EngineSession } from '../engine/session'
import { later } from '@/ui/timers'
import { runCommand } from '../model/run'
import { isPaletteKey, resolveKey, type KeyLike } from './keyboard'

export type ClipboardPayload = { text: string; html: string | null }

const BEFORE_INPUT: Readonly<Record<string, string>> = { deleteContentBackward: 'text.backspace', deleteContentForward: 'text.delete', insertParagraph: 'text.newParagraph' }

const PREFETCH_MS = 80
const TYPING_MS = 150

const NATIVE = new Set(['edit.copy', 'edit.cut', 'edit.paste', 'edit.pasteText'])

export type KeyOutcome = 'handled' | 'palette' | 'ignored'

export type InputOptions = { readOnly: () => boolean; apple: boolean; collab?: () => boolean }

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

export class InputController {
  private composing = false
  private preeditText = ''
  private listeners = new Set<() => void>()
  private markup: { text: string; html: string | null } | null = null
  private cancelPrefetch: (() => void) | null = null
  private typed = ''
  private cancelTyping: (() => void) | null = null

  constructor(private session: EngineSession, private options: InputOptions) {}

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener)
    return () => this.listeners.delete(listener)
  }

  preedit = (): string => this.preeditText

  isComposing(): boolean {
    return this.composing
  }

  keyDown(event: KeyLike & { isComposing?: boolean; keyCode?: number }): KeyOutcome {
    if (this.composing || event.isComposing || event.keyCode === 229) return 'ignored'
    if (isPaletteKey(event)) return 'palette'
    const found = resolveKey(this.session, event, this.options.apple)
    if (!found || NATIVE.has(found.id)) return 'ignored'
    this.flushTyping()
    const spec = this.session.commands().find((command) => command.id === found.id)
    if (this.options.readOnly() && spec?.replayable) return 'handled'
    void runCommand(this.session, found.id, found.params)
    return 'handled'
  }

  text(value: string): void {
    if (!value || this.options.readOnly()) return
    if (!this.options.collab?.()) {
      void this.session.run('text.insert', { text: value })
      return
    }
    this.typed += value
    if (/\s$/.test(value)) this.flushTyping()
    else this.holdTyping()
  }

  flushTyping(): void {
    this.cancelTyping?.()
    this.cancelTyping = null
    const text = this.typed
    this.typed = ''
    if (text) void this.session.run('text.insert', { text })
  }

  private holdTyping(): void {
    this.cancelTyping?.()
    this.cancelTyping = later(() => this.flushTyping(), TYPING_MS)
  }

  input(value: string): void {
    if (!this.composing) this.text(value)
  }

  beforeInput(inputType: string): boolean {
    if (this.composing || this.options.readOnly()) return false
    const id = BEFORE_INPUT[inputType]
    if (!id) return false
    this.flushTyping()
    void this.session.run(id, {})
    return true
  }

  compositionStart(): void {
    this.composing = true
    this.setPreedit('')
  }

  compositionUpdate(data: string): void {
    this.setPreedit(data)
  }

  compositionEnd(data: string): void {
    this.composing = false
    this.setPreedit('')
    this.text(data)
  }

  copy(): ClipboardPayload | null {
    const text = this.session.state().selectedText
    if (!text) return null
    return { text, html: this.markup?.text === text ? this.markup.html : null }
  }

  cut(): ClipboardPayload | null {
    this.flushTyping()
    const payload = this.copy()
    if (payload && !this.options.readOnly()) void this.session.run(this.options.collab?.() ? 'text.delete' : 'edit.cut', {})
    return payload
  }

  paste(payload: ClipboardPayload): boolean {
    if (this.options.readOnly() || (!payload.text && !payload.html)) return false
    this.flushTyping()
    if (this.options.collab?.()) void this.session.run('text.insert', { text: payload.text, paragraphs: true })
    else void this.session.run('edit.paste', payload.html ? { html: payload.html, text: payload.text } : { text: payload.text })
    return true
  }

  prefetch(): void {
    this.cancelPrefetch?.()
    this.cancelPrefetch = later(() => {
      this.cancelPrefetch = null
      void this.fetchMarkup()
    }, PREFETCH_MS)
  }

  async fetchMarkup(): Promise<void> {
    const text = this.session.state().selectedText
    if (!text || this.markup?.text === text) return
    const result = await this.session.query('edit.copy')
    const html = isRecord(result) && typeof result.html === 'string' ? result.html : null
    this.markup = { text, html }
  }

  private setPreedit(value: string): void {
    this.preeditText = value
    for (const listener of this.listeners) listener()
  }
}
