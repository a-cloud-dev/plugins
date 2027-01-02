import { useFormat, useT } from '@a-cloud/ui'
import type { Class, Field, Named, Row, Shelf } from '../generated.ts'

const REASONS = ['locked', 'damaged', 'large', 'stopped', 'pages'] as const

export const CLASSES: Class[] = ['invoice', 'reminder', 'contract', 'notice', 'offer', 'termination', 'statement', 'payslip', 'policy', 'receipt', 'certificate', 'letter']

export const nameOf = (names: Named[], id: number | null): string => names.find((one) => one.id === id)?.name ?? ''

export const frontOf = ({ file, version, look, state }: Row) => (state === 'failed' || look === 'words' ? { kind: 'sign' as const, icon: 'document' as const } : { kind: 'preview' as const, file, version })

export const canUnlock = ({ look, reason }: Row): boolean => look === 'pages' && reason === 'locked'

export const hasPages = ({ look, reason }: Row): boolean => look === 'pages' && !['locked', 'damaged', 'large'].includes(reason ?? '')

export function useSaid() {
  const t = useT()
  return ({ state, reason }: Row): string => {
    const known = REASONS.find((one) => one === reason)
    if (known) return t(`reason.${known}`)
    if (state === 'waiting') return t('state.waiting')
    return state === 'reading' ? t('state.reading') : ''
  }
}

export function useMoney() {
  const t = useT()
  return ({ about }: Row): string => {
    if (about.amount === null) return ''
    const value = about.amount / 100
    const style = about.currency ? { style: 'currency' as const, currency: about.currency } : { minimumFractionDigits: 2 }
    return new Intl.NumberFormat(t('language'), style).format(value)
  }
}

export function useKinds() {
  const t = useT()
  const byName = (one: Named, other: Named) => one.name.localeCompare(other.name, t('language'))
  return {
    named: (kinds: Named[]): Named[] => kinds.map((kind) => (kind.code && !kind.name ? { ...kind, name: t(`class.${kind.code}`) } : kind)).sort(byName),
    offered: (kinds: Named[]): Named[] => {
      const missing = CLASSES.filter((code) => !kinds.some((kind) => kind.code === code))
      return [...kinds, ...missing.map((code, at) => ({ id: -1 - at, name: t(`class.${code}`), code, parent: null, colour: null, is_inbox: false }))].sort(byName)
    },
  }
}

export function useFields({ senders, kinds }: Pick<Shelf, 'senders' | 'kinds'>) {
  const t = useT()
  const { fill } = useFormat()
  const senderOf = ({ sender, about }: Row) => nameOf(senders, sender) || (about.named ?? '')
  const kindOf = ({ kind, about }: Row) => nameOf(kinds, kind) || (about.class ? t(`class.${about.class}`) : '')
  const thingOf = (row: Row) => [kindOf(row), row.about.number ?? ''].filter(Boolean).join(' ')
  const titleOf = (row: Row): string => {
    const thing = thingOf(row)
    const sender = senderOf(row)
    if (sender && thing) return fill('title', { sender, thing })
    return sender || (kindOf(row) ? thing : '') || row.name
  }
  const linesOf = (row: Row): [string, string] => {
    const sender = senderOf(row)
    const thing = kindOf(row) || sender ? thingOf(row) : ''
    return sender ? [sender, thing] : [thing || row.name, '']
  }
  return { senderOf, kindOf, titleOf, linesOf }
}

export const isProposed = ({ about }: Row, field: Field): boolean => about.proposed.includes(field)
