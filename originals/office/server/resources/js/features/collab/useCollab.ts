import { useSyncExternalStore } from 'react'
import { CollabClient, type CollabOptions } from './client'
import { httpTransport } from './transport'

type Options = Omit<CollabOptions, 'transport'>

function lifecycle(client: CollabClient) {
  let listeners = 0
  return (listener: () => void) => {
    const off = client.subscribe(listener)
    listeners += 1
    if (listeners === 1) client.start()
    return () => {
      off()
      listeners -= 1
      if (listeners === 0) client.stop()
    }
  }
}

export function useCollab(options: Options) {
  const { client, subscribe } = clientFor(options)
  const snapshot = useSyncExternalStore(subscribe, client.getSnapshot)
  return {
    ...snapshot,
    getSnapshot: client.getSnapshot,
    submit: client.submit.bind(client),
    submitExclusive: client.submitExclusive.bind(client),
    checkpoint: client.checkpoint.bind(client),
    setFocus: client.setFocus.bind(client),
    reconnectNow: client.reconnectNow.bind(client),
    rebase: client.rebase.bind(client),
    beginSave: client.beginSave.bind(client),
    finishSave: client.finishSave.bind(client),
    drain: client.drain.bind(client),
    currentRevision: () => client.revision,
    connectionNow: () => client.connection || null,
  }
}

const built = new WeakMap<object, { client: CollabClient; subscribe: ReturnType<typeof lifecycle> }>()

function clientFor(options: Options) {
  const known = built.get(options.host)
  if (known) return known
  const client = new CollabClient({ ...options, transport: httpTransport })
  const made = { client, subscribe: lifecycle(client) }
  built.set(options.host, made)
  return made
}
