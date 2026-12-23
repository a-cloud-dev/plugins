import { Hotkey, type ComponentProps } from '@a-cloud/ui'

let silent = false

export function silence(off: boolean) {
  silent = off
}

export function Key(props: ComponentProps<'Hotkey'>) {
  return silent ? null : <Hotkey {...props} />
}
