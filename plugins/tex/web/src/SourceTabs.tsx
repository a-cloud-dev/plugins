import { useEffect, useRef, useState } from 'react'
import { FileCode2, X } from 'lucide-react'
import { RowButton, ToolbarButton, type ProjectSource } from '@acloud/plugin-sdk'

export function SourceTabs({ files, active, dirty, open }: {
  files: ProjectSource[]
  active: string
  dirty: Set<string>
  open: (path: string) => void
}) {
  const [paths, setPaths] = useState([active])
  const strip = useRef<HTMLDivElement>(null)
  useEffect(() => {
    setPaths(previous => {
      const remaining = previous.filter(path => files.some(file => file.path === path))
      if (!remaining.includes(active)) remaining.push(active)
      return remaining.length === previous.length && remaining.every((path, i) => previous[i] === path) ? previous : remaining
    })
  }, [files, active])
  useEffect(() => {
    strip.current?.querySelector('[aria-current]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  }, [paths, active])
  const close = (path: string, index: number) => {
    if (path === active) open(paths[index + 1] ?? paths[index - 1])
    setPaths(previous => previous.filter(item => item !== path))
  }
  return <div ref={strip} className="source-tabs pane-tools" role="group" aria-label="Open files">
    {paths.map((path, i) => {
      const name = path.split('/').at(-1)
      const unique = paths.filter(item => item.split('/').at(-1) === name).length === 1
      return <div className="source-tab" key={path}>
        <RowButton title={path} aria-label={'Switch to ' + path} aria-current={path === active ? 'page' : undefined}
          onClick={() => open(path)}>
          <FileCode2 size={14} /><span className="outline-title">{unique ? name : path}</span>
          {dirty.has(path) && <span aria-label="Unsaved">•</span>}
        </RowButton>
        {paths.length > 1 && <ToolbarButton label={'Close tab ' + path} icon={X} onClick={() => close(path, i)} />}
      </div>
    })}
  </div>
}
