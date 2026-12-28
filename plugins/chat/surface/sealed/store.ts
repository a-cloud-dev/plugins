export type Change = { put?: Record<string, Uint8Array>; drop?: string[] }

export interface DeviceStore {
  get(key: string): Promise<Uint8Array | undefined>
  change(change: Change): Promise<void>
}
