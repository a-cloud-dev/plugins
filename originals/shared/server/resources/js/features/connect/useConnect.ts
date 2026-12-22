import { usePage } from '@inertiajs/react'
import { useT } from '@/i18n'
import type { MenuEntry } from '@/ui/Menu'
import { fileEntries, personEntries, topicEntries, type Suite, type Topic, type TopicApp } from './entries'
import type { FileRef, PersonRef } from './intents'

type Connect = {
  person: (person: PersonRef, known?: boolean) => MenuEntry[]
  file: (file: FileRef) => MenuEntry[]
  topic: (topic: Topic, from?: TopicApp) => MenuEntry[]
}

export function usePageProps() {
  try {
    return usePage().props
  } catch {
    return null
  }
}

export function useConnect(): Connect {
  const t = useT()
  const props = usePageProps()
  const suite: Suite = { calls: props?.calls ?? false, disabled: props?.instance?.disabledApps ?? [], access: props?.access }
  return {
    person: (person, known) => personEntries(person, t, suite, known),
    file: (file) => fileEntries(file, t, suite),
    topic: (topic, from) => topicEntries(topic, t, suite, from),
  }
}
