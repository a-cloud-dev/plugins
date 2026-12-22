import { LABEL_SIGNALS, signalOf, type Signal } from '@/ui/theme/signal'

export function labelSignal(name: string): Signal {
  return signalOf(name, LABEL_SIGNALS)
}

export function labelTitle(name: string): string {
  return name.replaceAll('-', ' ').replaceAll('_', ' ')
}

export function labelAtom(text: string): string {
  return text.trim().toLowerCase().replace(/\s+/g, '-')
}
