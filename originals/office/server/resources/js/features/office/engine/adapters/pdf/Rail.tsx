import { useState } from 'react'
import { ArrowDownIcon, ArrowUpIcon, FileInputIcon, RotateCwIcon, Trash2Icon } from 'lucide-react'
import { useT } from '@/i18n'
import type { AdapterContext } from '@/ui/editor/adapter'
import type { EngineSession } from '@/ui/editor/engine/session'
import { runCommand } from '@/ui/editor/model/run'
import { ToolbarButton } from '@/ui/kit'
import { Button } from '@/ui/Button'
import { FileButton } from '@/ui/FileButton'
import { cn } from '@/ui/cn'
import { ResizablePane } from '@/ui/ResizablePane'
import { useIsPhone } from '@/ui/hooks/useMediaQuery'
import { devicePixelRatio } from '@/ui/hooks/usePageRaster'
import { bytesToBase64 } from './files'
import { goToPage, useCurrentPage, usePdfView } from './usePdfView'

const WIDTH = 144

function Thumb({ session, page, w, h, revision }: { session: EngineSession; page: number; w: number; h: number; revision: number }) {
  const scale = WIDTH / w
  const pixels = Math.min(2, scale * devicePixelRatio())
  return (
    <canvas
      key={`${page}:${revision}:${w}:${h}`}
      aria-hidden
      data-pdf-thumb={page}
      width={Math.max(1, Math.round(w * pixels))}
      height={Math.max(1, Math.round(h * pixels))}
      className="block bg-white"
      style={{ width: WIDTH, height: h * scale }}
      ref={(canvas) => {
        if (!canvas) return
        void session
          .tile({ page, x: 0, y: 0, w, h, scale: pixels })
          .then((raster) => canvas.isConnected && canvas.getContext('2d')?.putImageData(new ImageData(raster.rgba, raster.width, raster.height), 0, 0))
          .catch(() => canvas.getContext('2d')?.clearRect(0, 0, canvas.width, canvas.height))
      }}
    />
  )
}

export function Rail({ session, readOnly }: AdapterContext) {
  const t = useT()
  const phone = useIsPhone()
  const view = usePdfView(session)
  const here = useCurrentPage(session) - 1
  const [dragging, setDragging] = useState<number | null>(null)
  const selected = view.selectedPages
  const pick = (page: number) => {
    runCommand(session, 'page.select', { pages: [page] })
    goToPage(session, page)
  }
  const move = (page: number, to: number) => {
    if (to < 0 || to >= view.pages.length || to === page) return
    runCommand(session, 'page.move', { pages: [page], to })
  }
  const insert = async (picked: File) => {
    runCommand(session, 'page.insertFrom', { bytes: bytesToBase64(new Uint8Array(await picked.arrayBuffer())), name: picked.name, at: Math.max(-1, ...selected) + 1 })
  }
  const busy = readOnly || view.pages.length === 0
  if (phone) return null
  return (
    <ResizablePane as="nav" storageKey="pdf-rail" side="left" defaultWidth={208} minWidth={168} maxWidth={340} aria-label={t('office.pdf.pages')} data-testid="pdf-rail" className="border-r border-border bg-sidebar">
      <div className="flex h-dense items-center gap-1 border-b border-border px-2">
        <ToolbarButton label={t('office.pdf.moveUp')} icon={<ArrowUpIcon className="size-4" />} disabled={busy || (selected[0] ?? 0) === 0} onClick={() => move(selected[0] ?? 0, (selected[0] ?? 0) - 1)} />
        <ToolbarButton label={t('office.pdf.moveDown')} icon={<ArrowDownIcon className="size-4" />} disabled={busy || (selected[0] ?? 0) >= view.pages.length - 1} onClick={() => move(selected[0] ?? 0, (selected[0] ?? 0) + 1)} />
        <ToolbarButton label={t('office.pdf.rotate')} icon={<RotateCwIcon className="size-4" />} disabled={busy} onClick={() => runCommand(session, 'page.rotate', { pages: selected, degrees: 90 })} />
        <FileButton icon={FileInputIcon} label={t('office.pdf.insertFile')} disabled={busy} onPick={(picked) => void insert(picked)} />
        <ToolbarButton label={t('office.pdf.deletePage')} icon={<Trash2Icon className="size-4" />} disabled={busy || view.pages.length < 2} onClick={() => runCommand(session, 'page.delete', { pages: selected })} />
      </div>
      <ol className="min-h-0 flex-1 list-none space-y-2 overflow-y-auto p-2">
        {view.pages.map((page, index) => (
          <li
            key={index}
            draggable={!readOnly}
            onDragStart={() => setDragging(index)}
            onDragOver={(event) => dragging !== null && event.preventDefault()}
            onDrop={() => {
              if (dragging !== null) move(dragging, index)
              setDragging(null)
            }}
          >
            <Button variant="quiet" data-testid={`pdf-thumb-${index}`} aria-current={index === here} aria-pressed={selected.includes(index)} aria-label={t('office.pdf.pageN', { n: index + 1 })} className={cn('h-auto! w-full flex-col items-center gap-1 p-1', selected.includes(index) && 'bg-selected')} onClick={() => pick(index)}>
              <span className={cn('shrink-0 overflow-hidden rounded-sm border bg-background', index === here ? 'border-primary' : 'border-border')}>
                <Thumb session={session} page={index} w={page.w} h={page.h} revision={view.revision} />
              </span>
              <span className="text-xs text-muted-foreground">{page.label || index + 1}</span>
            </Button>
          </li>
        ))}
      </ol>
    </ResizablePane>
  )
}
