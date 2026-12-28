import { AlignCenter, AlignLeft, AlignRight, ArrowDownAZ, ArrowDownToLine, ArrowLeftToLine, ArrowRightToLine, ArrowUpToLine, BringToFront, Combine, Contrast, Crop, FlipHorizontal2, FlipVertical2, Grid2x2, Grid2x2X, Image, Layers, Minimize2, MoveHorizontal, PaintBucket, Palette as PaletteIcon, PanelTop, RotateCcw, RotateCw, Rows3, SendToBack, Sigma, SplitSquareHorizontal, SquareDashed, Subtitles, Sun, Table, TextWrap, Trash2, Type } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { Amount } from '../../ui/Amount.tsx'
import { Tick } from '../../ui/Tick.tsx'
import { button, menu, type Control, type Entry, type Group, type Tab } from '../../ui/ribbon.ts'
import { styleWords } from '../styleNames.ts'
import type { Model } from '../model.ts'
import { colourEntry } from '../../ui/look.tsx'
import { cellSign } from './signs.tsx'

const WRAPS: readonly (readonly [string, Words])[] = [
  ['inline', ['In line with text', 'Mit Text in Zeile']],
  ['square', ['Square', 'Quadrat']],
  ['tight', ['Tight', 'Passend']],
  ['through', ['Through', 'Transparent']],
  ['topAndBottom', ['Top and bottom', 'Oben und unten']],
  ['behindText', ['Behind text', 'Hinter den Text']],
  ['inFrontOfText', ['In front of text', 'Vor den Text']],
]
const SPOTS: readonly (readonly [string, Words])[] = [
  ['topLeft', ['Top left', 'Oben links']],
  ['topCenter', ['Top centre', 'Oben Mitte']],
  ['topRight', ['Top right', 'Oben rechts']],
  ['middleLeft', ['Middle left', 'Mitte links']],
  ['middleCenter', ['Middle', 'Mitte']],
  ['middleRight', ['Middle right', 'Mitte rechts']],
  ['bottomLeft', ['Bottom left', 'Unten links']],
  ['bottomCenter', ['Bottom centre', 'Unten Mitte']],
  ['bottomRight', ['Bottom right', 'Unten rechts']],
]

export const arrange: Group = {
  key: 'arrange',
  words: ['Arrange', 'Anordnen'],
  icon: Layers,
  blocks: [
    { big: menu('arrange.position', ['Position', 'Position'], SquareDashed, SPOTS.map(([preset, words]) => ({ id: 'arrange.position', params: { preset }, words }))) },
    { big: menu('arrange.wrap', ['Wrap text', 'Textumbruch'], TextWrap, WRAPS.map(([wrap, words]) => ({ id: 'arrange.wrap', params: { wrap }, words }))) },
    {
      stack: [
        button('arrange.bringForward', ['Bring forward', 'Ebene nach vorne'], BringToFront),
        button('arrange.sendBackward', ['Send backward', 'Ebene nach hinten'], SendToBack),
        menu('arrange.align', ['Align', 'Ausrichten'], AlignCenter, [
          { id: 'arrange.align', params: { value: 'left' }, words: ['Left', 'Linksbündig'], icon: AlignLeft },
          { id: 'arrange.align', params: { value: 'center' }, words: ['Centre', 'Zentriert'], icon: AlignCenter },
          { id: 'arrange.align', params: { value: 'right' }, words: ['Right', 'Rechtsbündig'], icon: AlignRight },
        ]),
      ],
    },
    {
      stack: [
        menu('arrange.rotate', ['Rotate', 'Drehen'], RotateCw, [
          { id: 'arrange.rotate', params: { direction: 'right' }, words: ['Right 90°', 'Rechtsdrehung 90 Grad'], icon: RotateCw },
          { id: 'arrange.rotate', params: { direction: 'left' }, words: ['Left 90°', 'Linksdrehung 90 Grad'], icon: RotateCcw },
          { id: 'arrange.rotate', params: { direction: 'flipVertical' }, words: ['Flip vertically', 'Vertikal kippen'], icon: FlipVertical2 },
          { id: 'arrange.rotate', params: { direction: 'flipHorizontal' }, words: ['Flip horizontally', 'Horizontal kippen'], icon: FlipHorizontal2 },
        ]),
        button('arrange.group', ['Group', 'Gruppieren'], Combine),
        button('arrange.ungroup', ['Ungroup', 'Gruppierung aufheben'], SplitSquareHorizontal),
      ],
    },
  ],
}

const sizes = (model: Model, id: string): Group => {
  const { held } = model.state.view
  const side = (key: 'width' | 'height', words: Words, value: number): Control => ({ kind: 'own', key, words, draw: () => <Amount words={words} value={value} unit="length" step={0.25} least={1} onChoose={(next) => model.run({ id, params: { [key]: next, lockAspect: id === 'picture.size' }, words })} /> })
  return { key: 'size', words: ['Size', 'Größe'], icon: Crop, blocks: [{ stack: [side('height', ['Height', 'Höhe'], held?.size[1] ?? 0), side('width', ['Width', 'Breite'], held?.size[0] ?? 0)] }] }
}

const PICTURE_STYLES: readonly (readonly [string, Words])[] = [
  ['simpleFrame', ['Simple frame', 'Einfacher Rahmen']],
  ['thickFrame', ['Thick frame', 'Dicker Rahmen']],
  ['rounded', ['Rounded', 'Abgerundet']],
  ['softEdge', ['Soft edge', 'Weiche Kante']],
  ['shadow', ['Shadow', 'Schatten']],
]
const RECOLOURS: readonly (readonly [string, Words])[] = [
  ['grayscale', ['Grayscale', 'Graustufen']],
  ['sepia', ['Sepia', 'Sepia']],
  ['washout', ['Washout', 'Ausgeblichen']],
  ['blackAndWhite', ['Black and white', 'Schwarzweiß']],
]

const steps = (key: 'brightness' | 'contrast', words: Words, icon: typeof Sun): Entry[] =>
  [-40, -20, 20, 40].map((amount) => {
    const text = `${amount > 0 ? '+' : ''}${amount} %`
    return { id: 'picture.corrections', params: { [key]: amount }, words: [`${words[0]} ${text}`, `${words[1]} ${text}`] as const, icon }
  })

const corrections: Entry[] = [...steps('brightness', ['Brightness', 'Helligkeit'], Sun), ...steps('contrast', ['Contrast', 'Kontrast'], Contrast)]

const altText: Group = {
  key: 'accessibility',
  words: ['Accessibility', 'Barrierefreiheit'],
  icon: Subtitles,
  blocks: [{ big: button('ui.altText', ['Alt text', 'Alternativtext'], Subtitles) }],
}

export const pictureTools = (model: Model): Tab => ({
  key: 'pictureTools',
  words: ['Picture format', 'Bildformat'],
  context: true,
  groups: [
    {
      key: 'adjust',
      words: ['Adjust', 'Anpassen'],
      icon: Sun,
      blocks: [
        { big: menu('', ['Corrections', 'Korrekturen'], Sun, corrections) },
        {
          stack: [
            menu('', ['Colour', 'Farbe'], PaletteIcon, RECOLOURS.map(([mode, words]) => ({ id: 'picture.color', params: { mode }, words }))),
            menu('', ['Transparency', 'Transparenz'], Contrast, [0, 15, 30, 50, 65, 80].map((percent) => ({ id: 'picture.transparency', params: { percent }, words: [`${percent} %`, `${percent} %`] as const }))),
            button('picture.reset', ['Reset picture', 'Bild zurücksetzen'], RotateCcw),
          ],
        },
        { stack: [button('ui.compress', ['Compress pictures', 'Bilder komprimieren'], Minimize2), button('ui.changePicture', ['Change picture', 'Bild ändern'], Image), button('picture.removeBackground', ['Remove background', 'Hintergrund entfernen'], SquareDashed)] },
      ],
    },
    {
      key: 'styles',
      words: ['Picture styles', 'Bildformatvorlagen'],
      icon: Image,
      blocks: [{ big: menu('', ['Styles', 'Vorlagen'], Image, PICTURE_STYLES.map(([style, words]) => ({ id: 'picture.style', params: { style }, words }))) }, { stack: [menu('', ['Border', 'Rahmen'], SquareDashed, [colourEntry(model, 'picture.border', ['Border', 'Rahmen'], undefined, null, null)])] }],
    },
    altText,
    arrange,
    { ...sizes(model, 'picture.size'), blocks: [{ big: button('ui.crop', ['Crop', 'Zuschneiden'], Crop) }, ...sizes(model, 'picture.size').blocks] },
  ],
})

export const groupTools = (model: Model): Tab => ({ key: 'shapeTools', words: ['Shape format', 'Formformat'], context: true, groups: [altText, arrange, sizes(model, 'picture.size')] })
export const objectTools = (model: Model): Tab => ({ key: 'objectTools', words: ['Format', 'Format'], context: true, groups: [altText, sizes(model, 'picture.size')] })

const DASHES: readonly (readonly [string, Words])[] = [
  ['solid', ['Solid', 'Durchgezogen']],
  ['dash', ['Dashes', 'Striche']],
  ['dot', ['Dots', 'Punkte']],
  ['dashDot', ['Dash and dot', 'Strich-Punkt']],
]

export const shapeTools = (model: Model): Tab => ({
  key: 'shapeTools',
  words: ['Shape format', 'Formformat'],
  context: true,
  groups: [
    {
      key: 'styles',
      words: ['Shape styles', 'Formenarten'],
      icon: PaintBucket,
      blocks: [
        {
          stack: [
            menu('', ['Fill', 'Fülleffekt'], PaintBucket, [colourEntry(model, 'shape.fill', ['Fill', 'Fülleffekt'], ['No fill', 'Keine Füllung'], null, null)]),
            menu('', ['Outline', 'Formkontur'], SquareDashed, [
              colourEntry(model, 'shape.outline', ['Outline', 'Formkontur'], ['No outline', 'Keine Kontur'], null, null),
              { heading: ['Weight', 'Stärke'] },
              ...[0.5, 1, 2.25, 4.5].map((width) => ({ id: 'shape.outline', params: { width }, words: [`${width} pt`, `${String(width).replace('.', ',')} pt`] as const })),
              { heading: ['Dashes', 'Striche'] },
              ...DASHES.map(([dash, words]) => ({ id: 'shape.outline', params: { dash }, words })),
            ]),
            menu('', ['Effects', 'Formeffekte'], Layers, [
              { id: 'shape.effects', params: { shadow: null, glow: null, softEdge: null }, words: ['None', 'Keine'] },
              { id: 'shape.effects', params: { shadow: { color: '000000', transparency: 60, blur: 4, distance: 3, angle: 45 } }, words: ['Shadow', 'Schatten'] },
              { id: 'shape.effects', params: { glow: { color: '5E6AD2', size: 8, transparency: 60 } }, words: ['Glow', 'Leuchten'] },
              { id: 'shape.effects', params: { softEdge: 5 }, words: ['Soft edge', 'Weiche Kante'] },
            ]),
          ],
        },
      ],
    },
    {
      key: 'text',
      words: ['Text', 'Text'],
      icon: Type,
      blocks: [
        {
          stack: [
            menu('shape.textDirection', ['Text direction', 'Textrichtung'], Type, [
              { id: 'shape.textDirection', params: { dir: 'horz' }, words: ['Horizontal', 'Horizontal'] },
              { id: 'shape.textDirection', params: { dir: 'vert' }, words: ['Rotated 90°', 'Um 90° gedreht'] },
              { id: 'shape.textDirection', params: { dir: 'vert270' }, words: ['Rotated 270°', 'Um 270° gedreht'] },
            ]),
            menu('shape.alignText', ['Align text', 'Text ausrichten'], AlignCenter, [
              { id: 'shape.alignText', params: { anchor: 't' }, words: ['Top', 'Oben'] },
              { id: 'shape.alignText', params: { anchor: 'ctr' }, words: ['Middle', 'Mitte'] },
              { id: 'shape.alignText', params: { anchor: 'b' }, words: ['Bottom', 'Unten'] },
            ]),
          ],
        },
      ],
    },
    altText,
    arrange,
    sizes(model, 'shape.size'),
  ],
})

const LOOKS: readonly (readonly [string, Words])[] = [
  ['headerRow', ['Header row', 'Überschrift']],
  ['totalRow', ['Total row', 'Ergebniszeile']],
  ['bandedRows', ['Banded rows', 'Gebänderte Zeilen']],
  ['firstColumn', ['First column', 'Erste Spalte']],
  ['lastColumn', ['Last column', 'Letzte Spalte']],
  ['bandedColumns', ['Banded columns', 'Gebänderte Spalten']],
]
const EDGES: readonly (readonly [string, Words])[] = [
  ['all', ['All borders', 'Alle Rahmenlinien']],
  ['outside', ['Outside borders', 'Rahmenlinien außen']],
  ['inside', ['Inside borders', 'Rahmenlinien innen']],
  ['top', ['Top border', 'Rahmenlinie oben']],
  ['bottom', ['Bottom border', 'Rahmenlinie unten']],
  ['left', ['Left border', 'Rahmenlinie links']],
  ['right', ['Right border', 'Rahmenlinie rechts']],
  ['none', ['No border', 'Kein Rahmen']],
]

export const tableDesign = (model: Model): Tab => {
  const look = (key: string, words: Words): Control => ({
    kind: 'own',
    key,
    words,
    draw: () => <Tick words={words} on={model.state.table?.look[key] === true} onChange={(on) => model.run({ id: 'table.look', params: { [key]: on }, words })} />,
  })
  const styles = model.styles.filter(({ kind }) => kind === 'table')
  return {
    key: 'tableDesign',
    words: ['Table design', 'Tabellenentwurf'],
    context: true,
    groups: [
      { key: 'options', words: ['Style options', 'Optionen für Vorlagen'], icon: Table, blocks: [{ stack: LOOKS.slice(0, 3).map(([key, words]) => look(key, words)) }, { stack: LOOKS.slice(3).map(([key, words]) => look(key, words)) }] },
      { key: 'styles', words: ['Table styles', 'Tabellenformatvorlagen'], icon: Table, blocks: [{ big: menu('', ['Styles', 'Vorlagen'], Table, styles.map(({ id, name }) => ({ id: 'table.style', params: { style: id }, words: styleWords(name), on: () => model.state.table?.style === id }))) }, { big: menu('', ['Shading', 'Schattierung'], PaintBucket, [colourEntry(model, 'table.shading', ['Shading', 'Schattierung'], ['No colour', 'Keine Farbe'], null, null)]) }] },
      { key: 'borders', words: ['Borders', 'Rahmen'], icon: Grid2x2, blocks: [{ big: menu('', ['Borders', 'Rahmen'], Grid2x2, EDGES.map(([kind, words]) => ({ id: 'table.borders', params: { kind }, words }))) }] },
    ],
  }
}

const ALIGNS = ['top', 'center', 'bottom'] as const
const SIDES = ['Left', 'Center', 'Right'] as const
const GERMAN = { top: 'oben', center: 'Mitte', bottom: 'unten', Left: 'links', Center: 'zentriert', Right: 'rechts' }
const SIGNS = ALIGNS.map((down) => SIDES.map((side) => cellSign(down, side)))

export const tableLayout = (model: Model): Tab => {
  const amount = (key: 'height' | 'width', words: Words, value: number): Control => ({
    kind: 'own',
    key,
    words,
    draw: () => <Amount words={words} value={value} unit="length" step={0.25} least={0} onChoose={(next) => model.run(key === 'height' ? { id: 'table.rowHeight', params: { height: next }, words } : { id: 'table.columnWidth', params: { width: next }, words })} />,
  })
  return {
    key: 'tableLayout',
    words: ['Table layout', 'Tabellenlayout'],
    context: true,
    groups: [
      {
        key: 'table',
        words: ['Table', 'Tabelle'],
        icon: Table,
        blocks: [{ stack: [menu('', ['Select', 'Auswählen'], SquareDashed, [{ id: 'table.selectCell', words: ['Cell', 'Zelle'] }, { id: 'table.selectColumn', words: ['Column', 'Spalte'] }, { id: 'table.selectRow', words: ['Row', 'Zeile'] }, { id: 'table.selectTable', words: ['Table', 'Tabelle'] }]), button('ui.tableProperties', ['Properties', 'Eigenschaften'], Table)] }],
      },
      {
        key: 'rows',
        words: ['Rows & columns', 'Zeilen und Spalten'],
        icon: Rows3,
        blocks: [
          { big: menu('', ['Delete', 'Löschen'], Trash2, [{ id: 'ui.deleteCells', words: ['Cells…', 'Zellen …'] }, { id: 'table.deleteColumn', words: ['Columns', 'Spalten'] }, { id: 'table.deleteRow', words: ['Rows', 'Zeilen'] }, { id: 'table.deleteTable', words: ['Table', 'Tabelle'] }]) },
          { stack: [button('table.insertRowAbove', ['Insert above', 'Darüber einfügen'], ArrowUpToLine), button('table.insertRowBelow', ['Insert below', 'Darunter einfügen'], ArrowDownToLine)] },
          { stack: [button('table.insertColumnLeft', ['Insert left', 'Links einfügen'], ArrowLeftToLine), button('table.insertColumnRight', ['Insert right', 'Rechts einfügen'], ArrowRightToLine)] },
        ],
      },
      { key: 'merge', words: ['Merge', 'Zusammenführen'], icon: Combine, blocks: [{ stack: [button('table.merge', ['Merge cells', 'Zellen verbinden'], Combine), button('ui.splitCells', ['Split cells', 'Zellen teilen'], SplitSquareHorizontal), button('table.splitTable', ['Split table', 'Tabelle teilen'], Grid2x2X)] }] },
      {
        key: 'size',
        words: ['Cell size', 'Zellengröße'],
        icon: MoveHorizontal,
        blocks: [
          { stack: [amount('height', ['Height', 'Höhe'], model.state.table?.row?.height || (model.state.status.rowHeight ?? 0)), amount('width', ['Width', 'Breite'], model.state.table?.columnWidth ?? 0), menu('', ['AutoFit', 'AutoAnpassen'], MoveHorizontal, [{ id: 'table.autofit', params: { mode: 'contents' }, words: ['To contents', 'Inhalt automatisch anpassen'] }, { id: 'table.autofit', params: { mode: 'window' }, words: ['To page width', 'Fenster automatisch anpassen'] }, { id: 'table.autofit', params: { mode: 'fixed' }, words: ['Fixed width', 'Feste Spaltenbreite'] }])] },
          { stack: [button('table.distributeRows', ['Distribute rows', 'Zeilen verteilen'], Rows3), button('table.distributeColumns', ['Distribute columns', 'Spalten verteilen'], Grid2x2)] },
        ],
      },
      {
        key: 'alignment',
        words: ['Alignment', 'Ausrichtung'],
        icon: AlignCenter,
        blocks: [{ rows: ALIGNS.map((down, row) => SIDES.map((side, column) => button('table.cellAlign', [`Align ${down} ${side.toLowerCase()}`, `Ausrichten: ${GERMAN[down]} ${GERMAN[side]}`], SIGNS[row]?.[column] ?? AlignCenter, { params: { value: down === 'center' && side === 'Center' ? 'center' : `${down}${side}` } }))) }, { big: button('table.textDirection', ['Text direction', 'Textrichtung'], Type) }],
      },
      { key: 'data', words: ['Data', 'Daten'], icon: ArrowDownAZ, blocks: [{ big: button('ui.tableSort', ['Sort', 'Sortieren'], ArrowDownAZ) }, { stack: [button('table.repeatHeader', ['Repeat header row', 'Überschriften wiederholen'], PanelTop), button('table.toText', ['Convert to text', 'In Text konvertieren'], Type), button('ui.tableFormula', ['Formula', 'Formel'], Sigma)] }] },
    ],
  }
}
