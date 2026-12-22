import { useStoredValue, writeStored } from '@/ui/hooks/useStoredValue'

export type CompanionTab = 'ai' | 'today' | 'tasks' | 'notes'

const TAB_KEY = 'acloud.companion.tab'
const LAST_KEY = 'acloud.companion.last'

function parseTab(value: string): CompanionTab | null {
  return value === 'ai' || value === 'today' || value === 'tasks' || value === 'notes' ? value : null
}

export function useCompanionTab(): CompanionTab | null {
  return parseTab(useStoredValue(TAB_KEY, ''))
}

export function setCompanionTab(tab: CompanionTab | null): void {
  if (tab !== null) writeStored(LAST_KEY, tab)
  writeStored(TAB_KEY, tab ?? '')
}

export function toggleCompanion(current: CompanionTab | null, fallback: CompanionTab = 'today'): void {
  if (current !== null) {
    writeStored(TAB_KEY, '')
    return
  }
  writeStored(TAB_KEY, fallback)
}

export function toggleCompanionAi(current: CompanionTab | null): void {
  setCompanionTab(current === 'ai' ? null : 'ai')
}

export function useCompanionLast(): CompanionTab {
  return parseTab(useStoredValue(LAST_KEY, 'today')) ?? 'today'
}

export function useCompanionNote(userId: number): string {
  return useStoredValue(`acloud.companion.note.${userId}`, '')
}

export function writeCompanionNote(userId: number, text: string): void {
  writeStored(`acloud.companion.note.${userId}`, text)
}
