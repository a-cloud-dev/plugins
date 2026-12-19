import { useEffect, useMemo, useRef, useState } from 'react'
import { Plus, Sigma } from 'lucide-react'
import {
  Button,
  Chip,
  Input,
  Toolbar,
  ToolbarDivider,
  usePluginEditor,
  type ZipEntries,
} from '@acloud/plugin-sdk'
import { cellId, colLabel, evaluateCell, readXlsx, writeXlsx, type SheetData } from './xlsx'

const ROWS = 40
const COLS = 16

export function App() {
  const [entries, setEntries] = useState<ZipEntries>({})
  const [sheets, setSheets] = useState<SheetData[]>([{ name: 'Sheet1', path: 'xl/worksheets/sheet1.xml', cells: {} }])
  const [activeSheetIdx, setActiveSheetIdx] = useState(0)
  const [activeCell, setActiveCell] = useState('A1')
  const stateRef = useRef({ entries, sheets })
  stateRef.current = { entries, sheets }

  const editor = usePluginEditor((loaded) => {
    const parsed = readXlsx(loaded.bytes)
    setEntries(parsed.entries)
    setSheets(parsed.sheets)
    setActiveSheetIdx(0)
    setActiveCell('A1')
  })

  useEffect(() => {
    editor.registerSaveHandler(() => {
      editor.saveBytes(writeXlsx(stateRef.current))
    })
  }, [editor])

  const sheet = sheets[activeSheetIdx] ?? sheets[0]
  const canEdit = editor.file?.canEdit ?? false
  const rawFormula = sheet.cells[activeCell] ?? ''

  const setCell = (ref: string, value: string) => {
    if (!canEdit) return
    setSheets((prev) =>
      prev.map((s, idx) =>
        idx === activeSheetIdx ? { ...s, cells: { ...s.cells, [ref]: value } } : s,
      ),
    )
    editor.setDirty(true)
  }

  const addSheet = () => {
    if (!canEdit) return
    const nextNum = sheets.length + 1
    setSheets((prev) => [
      ...prev,
      { name: `Sheet${nextNum}`, path: `xl/worksheets/sheet${nextNum}.xml`, cells: {} },
    ])
    setActiveSheetIdx(sheets.length)
    editor.setDirty(true)
  }

  const nonEmptyCount = useMemo(
    () => Object.values(sheet.cells).filter((v) => v.trim() !== '').length,
    [sheet.cells],
  )

  return (
    <div className="ac-app ac-col">
      <Toolbar>
        <Chip tone="primary">{activeCell}</Chip>
        <Sigma size={15} className="ac-muted" />
        <Input
          value={rawFormula}
          readOnly={!canEdit}
          placeholder="Enter value or formula (e.g. =SUM(A1:A10))"
          onChange={(e) => setCell(activeCell, e.target.value)}
          style={{ flex: 1, height: 30, fontFamily: 'ui-monospace, SFMono-Regular, Menlo, monospace' }}
        />
        <ToolbarDivider />
        <Chip>{nonEmptyCount} cells</Chip>
      </Toolbar>

      <div className="ac-scroll">
        <table style={{ borderCollapse: 'collapse', tableLayout: 'fixed', width: COLS * 112 + 44 }}>
          <thead>
            <tr>
              <th
                style={{
                  position: 'sticky',
                  top: 0,
                  left: 0,
                  zIndex: 3,
                  width: 44,
                  height: 28,
                  background: 'var(--color-sidebar)',
                  border: '1px solid var(--color-border)',
                }}
              />
              {Array.from({ length: COLS }, (_, c) => (
                <th
                  key={c}
                  style={{
                    position: 'sticky',
                    top: 0,
                    zIndex: 2,
                    width: 112,
                    height: 28,
                    background: 'var(--color-sidebar)',
                    border: '1px solid var(--color-border)',
                    fontSize: 12,
                    fontWeight: 600,
                    color: 'var(--color-muted-foreground)',
                  }}
                >
                  {colLabel(c)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {Array.from({ length: ROWS }, (_, r) => (
              <tr key={r}>
                <th
                  style={{
                    position: 'sticky',
                    left: 0,
                    zIndex: 1,
                    width: 44,
                    height: 28,
                    background: 'var(--color-sidebar)',
                    border: '1px solid var(--color-border)',
                    fontSize: 11,
                    fontWeight: 500,
                    color: 'var(--color-muted-foreground)',
                  }}
                >
                  {r + 1}
                </th>
                {Array.from({ length: COLS }, (_, c) => {
                  const ref = cellId(r, c)
                  const isSel = ref === activeCell
                  const display = isSel ? rawFormula : evaluateCell(ref, sheet.cells)
                  return (
                    <td
                      key={ref}
                      onClick={() => setActiveCell(ref)}
                      style={{
                        padding: 0,
                        border: isSel ? '2px solid var(--color-primary)' : '1px solid var(--color-border)',
                        background: 'var(--color-background)',
                      }}
                    >
                      <input
                        value={display}
                        readOnly={!canEdit}
                        onFocus={() => setActiveCell(ref)}
                        onChange={(e) => setCell(ref, e.target.value)}
                        onKeyDown={(e) => {
                          if (e.key === 'Enter') {
                            e.preventDefault()
                            setActiveCell(cellId(Math.min(ROWS - 1, r + 1), c))
                          }
                        }}
                        style={{
                          width: '100%',
                          height: 26,
                          border: 0,
                          outline: 'none',
                          padding: '0 6px',
                          background: 'transparent',
                          color: 'var(--color-foreground)',
                          fontSize: 13,
                          textAlign: !isSel && display !== '' && Number.isFinite(Number(display)) ? 'right' : 'left',
                        }}
                      />
                    </td>
                  )
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div
        className="ac-row"
        style={{
          height: 36,
          padding: '0 10px',
          gap: 6,
          background: 'var(--color-sidebar)',
          borderTop: '1px solid var(--color-border)',
          flexShrink: 0,
        }}
      >
        {sheets.map((s, idx) => (
          <Button
            key={s.path}
            variant={idx === activeSheetIdx ? 'tonal' : 'text'}
            compact
            onClick={() => {
              setActiveSheetIdx(idx)
              setActiveCell('A1')
            }}
          >
            {s.name}
          </Button>
        ))}
        {canEdit ? (
          <Button variant="text" compact onClick={addSheet}>
            <Plus size={13} />
            Add sheet
          </Button>
        ) : null}
      </div>
    </div>
  )
}
