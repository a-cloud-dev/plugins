declare module 'node:fs' {
  export function existsSync(path: string): boolean
  export function readFileSync(path: string): Uint8Array<ArrayBuffer>
}
declare module 'node:url' {
  export function fileURLToPath(url: string): string
}
