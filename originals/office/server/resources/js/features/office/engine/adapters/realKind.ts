import { existsSync, readFileSync } from 'node:fs'
import { EngineSession } from '@/ui/editor/engine/session'
import type { EngineKind } from '@/ui/editor/engine/types'
import { WorkerBackend, type WorkerLike } from '@/ui/editor/engine/worker'

type Handler = (request: { id: number; method: string; args?: object }) => Promise<{ response: unknown; transfer: unknown[] }>

const FACES = ['LiberationSans-Regular', 'LiberationSerif-Regular', 'Carlito-Regular']

export const kindBuilt = (kind: EngineKind): boolean => existsSync(`resources/js/generated/editor/${kind}/acloud_editor_wasm_bg.wasm`)

function inProcessWorker(handle: Handler): WorkerLike {
  const listeners: ((event: MessageEvent) => void)[] = []
  return {
    postMessage: (message) => {
      void handle(message).then(({ response }) => {
        for (const listener of listeners) listener(new MessageEvent('message', { data: response }))
      })
    },
    addEventListener: (_type, listener) => {
      listeners.push(listener)
    },
  }
}

export async function openKind(kind: EngineKind, name: string, bytes: Uint8Array): Promise<EngineSession> {
  const directory = `resources/js/generated/editor/${kind}`
  const { createHandler } = await import(`../../../../generated/editor/${kind}/worker-handler.js`)
  const glue = await import(`../../../../generated/editor/${kind}/acloud_editor_wasm.js`)
  glue.initSync({ module: readFileSync(`${directory}/acloud_editor_wasm_bg.wasm`) })
  if (typeof glue.addFont === 'function') {
    for (const face of FACES) {
      const path = `public/engine-fonts/${face}.ttf`
      if (existsSync(path)) glue.addFont(readFileSync(path))
    }
  }
  const worker = new WorkerBackend(inProcessWorker(createHandler(glue)))
  await worker.open(kind, name, bytes)
  return EngineSession.fromBackend(worker.backend(), kind)
}

export async function windowOf<T>(session: EngineSession, query: unknown): Promise<T> {
  const found = await session.window(query)
  if (found === null || found === undefined) throw new Error('the engine gave no view')
  const typed: T = JSON.parse(JSON.stringify(found))
  return typed
}
