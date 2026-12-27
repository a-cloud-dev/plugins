import type { Host } from './host.ts'
import { stemOf } from './panels/ExportPanel.tsx'
import type { Picked } from './picked.ts'

const PAPER = { width: 595, height: 842 }

const nameOf = (stem: string, pages: readonly number[]): string => {
  const [first = 0, last = 0] = [pages[0], pages.at(-1)]
  return `${stem} ${first === last ? first + 1 : `${first + 1}-${last + 1}`}.pdf`
}

export const chosenPages = ({ frame }: Host): number[] => [...frame.get().sheets].sort((a, b) => a - b)

export function arranging(host: Host) {
  const { session, saving, file, frame } = host
  const pages = chosenPages(host)
  const choose = (sheets: Iterable<number>) => frame.set({ sheets: new Set(sheets) })
  const end = pages.length > 0 ? (pages.at(-1) ?? 0) + 1 : session.store.get().view.pages.length
  return {
    choose,
    move: async (to: number) => {
      const start = to - pages.filter((page) => page < to).length
      const acted = await session.act({ on: 'sheet', do: 'move', pages, to: start })
      if (acted?.changed) choose(pages.map((_, at) => start + at))
    },
    turn: (by: number) => void session.act({ on: 'sheet', do: 'turn', pages, by }),
    remove: () => void session.act({ on: 'sheet', do: 'remove', pages }).then((acted) => acted?.changed && choose([])),
    copy: () => void session.act({ on: 'sheet', do: 'copy', pages }),
    blank: () => {
      const { width, height } = session.store.get().view.pages[Math.max(0, end - 1)] ?? PAPER
      void session.act({ on: 'sheet', do: 'blank', at: end, width, height })
    },
    insert: async ([picked]: Picked[]) => {
      if (picked) await session.act({ on: 'sheet', do: 'insert', at: end, name: picked.name, pages: null }, picked.bytes)
    },
    take: async () => {
      const bytes = await session.export('pages', { pages })
      if (bytes) await saving.export([{ name: nameOf(stemOf(file.name), pages), bytes }], session.refuse)
    },
  }
}
