import type { Picture } from './word.ts'

export type Asked = { bytes: Uint8Array<ArrayBuffer>; isWord: boolean; folder: string; isPart: boolean; language: string; files: string[] }
export type Made = { words: string; needs: string[]; pictures: Picture[]; lost: number }
