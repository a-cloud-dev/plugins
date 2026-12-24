import { drawingOf } from '../core/drawings.ts'
import type { OpenFile } from '../core/file.ts'

export function Logo({ kind, assets }: { kind: OpenFile['kind']; assets: string }) {
  return <img className="logo" src={drawingOf(kind, assets)} width="20" height="20" alt="" />
}
