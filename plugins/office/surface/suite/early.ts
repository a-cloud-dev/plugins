type Key = Pick<KeyboardEvent, 'key' | 'code' | 'shiftKey'>

const WHOLE = new Set(['Enter', 'Backspace', 'Delete', 'Tab', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End'])
const MOST = 2000
const TRIES = 60

const rest = (ms: number): Promise<void> => new Promise((ready) => setTimeout(ready, ms))

function isPlain(event: KeyboardEvent): boolean {
  const { key, ctrlKey, altKey, metaKey } = event
  if (event.isComposing) return false
  if (ctrlKey || altKey || metaKey) return key.length === 1 && event.getModifierState('AltGraph')
  return key.length === 1 || WHOLE.has(key)
}

const isFree = (target: EventTarget | null): boolean => !(target instanceof Element && target.closest('input, textarea, button, a, select'))

function put({ key, code, shiftKey }: Key, field: HTMLElement): void {
  const goesOn = field.dispatchEvent(new KeyboardEvent('keydown', { key, code, shiftKey, bubbles: true, cancelable: true }))
  if (goesOn && key.length === 1) document.execCommand('insertText', false, key)
}

export class Early {
  private keys: Key[] = []
  private field: HTMLElement | null = null

  constructor() {
    addEventListener('keydown', this.take, true)
  }

  drop(): void {
    this.keys = []
  }

  end(): void {
    this.drop()
    removeEventListener('keydown', this.take, true)
  }

  async give(find: () => HTMLElement | null): Promise<void> {
    for (let tries = 0; !find() && tries < TRIES; tries += 1) await rest(50)
    const field = find()
    if (!field) return this.end()
    if (isFree(document.activeElement)) field.focus({ preventScroll: true })
    this.field = field
    for (let key = this.keys.shift(); key; key = this.keys.shift()) {
      if (document.activeElement !== field) break
      put(key, field)
      await rest(0)
    }
    this.end()
  }

  private take = (event: KeyboardEvent): void => {
    if (!event.isTrusted || !isPlain(event)) return
    if (event.target !== this.field && !isFree(event.target)) return
    if (this.keys.length < MOST) this.keys.push({ key: event.key, code: event.code, shiftKey: event.shiftKey })
    event.preventDefault()
    event.stopImmediatePropagation()
  }
}
