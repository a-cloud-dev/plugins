import type { CSSProperties } from 'react'
import { useSession } from '../host.ts'
import type { Box } from '../model.ts'

export function useBeside(page: number, box: Box, scale: number): CSSProperties {
  const width = useSession(({ view }) => view.pages[page]?.width ?? 0)
  const across = box[0] + box[2] / 2 > width / 2 ? { right: 0 } : { left: 0 }
  return { position: 'absolute', ...across, top: box[3] * scale > innerHeight / 2 ? 8 : box[3] * scale + 10 }
}
