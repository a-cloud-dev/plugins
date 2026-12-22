import { useStoredValue, writeStored } from '@/ui/hooks/useStoredValue'

const KEY = 'acloud.contacts.labels'

export function parseLabels(text: string): string[] {
  try {
    const value: unknown = JSON.parse(text)
    return Array.isArray(value) ? value.filter((entry): entry is string => typeof entry === 'string') : []
  } catch {
    return []
  }
}

export function mergeLabels(known: readonly string[], local: readonly string[]): string[] {
  return [...new Set([...known, ...local])].sort((a, b) => a.localeCompare(b))
}

export function usePendingLabels(): string[] {
  return parseLabels(useStoredValue(KEY, '[]'))
}

export function addPendingLabel(current: readonly string[], name: string): void {
  writeStored(KEY, JSON.stringify([...new Set([...current, name])]))
}

export function removePendingLabel(current: readonly string[], name: string): void {
  writeStored(KEY, JSON.stringify(current.filter((entry) => entry !== name)))
}
