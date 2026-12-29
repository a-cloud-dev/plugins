import type { Shelf } from './shelf.ts'

export type Letter = { id: string; kind: string; method: string; path: string; body: unknown }
export type Standing = { person: string; hasIdentity: boolean; identity: string | null; isOther: boolean; devices: { id: string; isVouched: boolean }[] }
export type Pairing = { id: string; stage: 'waiting' | 'asked' | 'compare' | 'confirmed' | 'done' | 'ended'; isMine: boolean; signs: { sign: string; name: string }[] }
export type Opened = { type: string; content: Record<string, unknown>; trust: 'vouched' | 'restored' | 'nobody' | 'repeated'; turn: { session: string; index: number } }
export type Made = { key: string; notes: Record<string, unknown>; backup: unknown }

export type Keys = {
  letters(): Promise<string>
  told(id: string, kind: string, answer: string): Promise<void>
  knows(people: string[]): Promise<void>
  prepares(room: string, people: string[]): Promise<string>
  seals(room: string, people: string[], kind: string, content: string): Promise<string>
  opens(room: string, event: string): Promise<string>
  hears(news: string): Promise<string>
  isSigned(): Promise<boolean>
  signs(): Promise<string>
  makesRecovery(): Promise<string>
  beginsBackup(version: string): Promise<void>
  backsUp(): Promise<string>
  comesBack(typed: string, notes: string): Promise<string>
  takesBack(version: string, backup: string, kept: string): Promise<number>
  standing(people: string[]): Promise<string>
  accepts(person: string): Promise<void>
  pairings(): string
  asksDevice(): Promise<string>
  agrees(id: string): Promise<string>
  ends(id: string): Promise<string>
  goesOn(): Promise<string>
  matches(id: string): Promise<string>
  missesSecrets(): Promise<boolean>
  wasGivenBackup(): Promise<boolean>
}

export type Library = {
  default(from: { module_or_path: string }): Promise<unknown>
  sealsFile(bytes: Uint8Array): [Uint8Array, string]
  opensFile(bytes: Uint8Array, opens: string): Uint8Array
  Keys: { open(shelf: Shelf, person: string, device: string): Promise<Keys> }
}

let loading: Promise<Library> | null = null

async function load(assets: string): Promise<Library> {
  const base = `${new URL(assets, location.href).href.replace(/\/$/, '')}/keys/`
  const library: Library = await import(/* @vite-ignore */ `${base}keys.js`)
  await library.default({ module_or_path: `${base}keys_bg.wasm` })
  return library
}

export function libraryFrom(assets: string): Promise<Library> {
  loading ??= load(assets).catch((error: unknown) => {
    loading = null
    throw error
  })
  return loading
}
