import type { SurfaceStore } from '../../surface/sealed/shelf.ts'

export type Device = SurfaceStore & { held: Map<string, Uint8Array>; why: string }

export function onDevice(): Device {
  const held = new Map<string, Uint8Array>()
  const opened = async (): Promise<void> => {
    if (device.why !== '') throw Object.assign(new Error(device.why), { code: device.why })
  }
  const device: Device = {
    held,
    why: '',
    get: async (names) => opened().then(() => [...names].map((name) => held.get(name))),
    keys: async (prefix = '') => opened().then(() => [...held.keys()].filter((name) => name.startsWith(prefix))),
    change: async ({ put = {}, delete: gone = [] }) => {
      await opened()
      for (const [name, value] of put instanceof Map ? put : Object.entries(put)) held.set(name, value)
      for (const name of gone) held.delete(name)
    },
    lock: async (_, work) => work(),
    clear: async () => {
      device.why = ''
      held.clear()
    },
    beforeSignOut: async () => undefined,
  }
  return device
}
