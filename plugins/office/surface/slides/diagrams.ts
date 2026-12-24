import type { Words } from '../core/words.ts'

export type DiagramKind = { kind: string; words: Words; group: 'list' | 'process' | 'cycle' | 'hierarchy' | 'relation' | 'matrix' | 'picture' }

const made = (group: DiagramKind['group'], list: readonly (readonly [string, Words])[]): readonly DiagramKind[] => list.map(([kind, words]) => ({ kind, words, group }))

export const DIAGRAMS: readonly DiagramKind[] = [
  ...made('list', [
    ['list', ['List', 'Liste']],
    ['blockList', ['Block list', 'Blockliste']],
    ['hBulletList', ['Horizontal bullet list', 'Horizontale Aufzählung']],
    ['verticalBoxList', ['Vertical box list', 'Vertikale Kastenliste']],
    ['trapezoidList', ['Trapezoid list', 'Trapezliste']],
    ['tableList', ['Table list', 'Tabellenliste']],
  ]),
  ...made('process', [
    ['process', ['Basic process', 'Einfacher Prozess']],
    ['chevron', ['Chevron process', 'Chevronprozess']],
    ['verticalProcess', ['Vertical process', 'Vertikaler Prozess']],
    ['stepUp', ['Step up process', 'Ansteigender Prozess']],
    ['timeline', ['Timeline', 'Zeitachse']],
    ['accentProcess', ['Accent process', 'Akzentprozess']],
    ['continuousBlockProcess', ['Continuous block process', 'Fortlaufender Blockprozess']],
    ['bendingProcess', ['Bending process', 'Umgebrochener Prozess']],
    ['funnel', ['Funnel', 'Trichter']],
    ['gear', ['Gears', 'Zahnräder']],
  ]),
  ...made('cycle', [
    ['cycle', ['Basic cycle', 'Einfacher Kreis']],
    ['blockCycle', ['Block cycle', 'Blockkreis']],
    ['textCycle', ['Text cycle', 'Textkreis']],
    ['continuousCycle', ['Continuous cycle', 'Fortlaufender Kreis']],
    ['segmentedCycle', ['Segmented cycle', 'Segmentierter Kreis']],
    ['multidirectionalCycle', ['Multidirectional cycle', 'Multidirektionaler Kreis']],
    ['radial', ['Radial', 'Radial']],
    ['pie', ['Pie', 'Kreisausschnitte']],
  ]),
  ...made('hierarchy', [
    ['hierarchy', ['Hierarchy', 'Hierarchie']],
    ['orgChart', ['Organisation chart', 'Organigramm']],
    ['nameTitleOrgChart', ['Organisation chart with titles', 'Organigramm mit Titeln']],
    ['halfCircleOrgChart', ['Half circle organisation chart', 'Halbkreisorganigramm']],
    ['horizontalHierarchy', ['Horizontal hierarchy', 'Horizontale Hierarchie']],
  ]),
  ...made('relation', [
    ['pyramid', ['Pyramid', 'Pyramide']],
    ['invertedPyramid', ['Inverted pyramid', 'Umgekehrte Pyramide']],
    ['segmentedPyramid', ['Segmented pyramid', 'Segmentierte Pyramide']],
    ['venn', ['Venn', 'Venn']],
    ['linearVenn', ['Linear Venn', 'Lineares Venn']],
    ['stackedVenn', ['Stacked Venn', 'Gestapeltes Venn']],
    ['target', ['Target', 'Zielscheibe']],
    ['nestedTarget', ['Nested target', 'Geschachteltes Ziel']],
  ]),
  ...made('matrix', [
    ['matrix', ['Matrix', 'Matrix']],
    ['titledMatrix', ['Titled matrix', 'Matrix mit Titel']],
    ['gridMatrix', ['Grid matrix', 'Rastermatrix']],
    ['cycleMatrix', ['Cycle matrix', 'Kreismatrix']],
  ]),
  ...made('picture', [
    ['pictureList', ['Picture list', 'Bilderliste']],
    ['pictureCaption', ['Picture captions', 'Bilder mit Beschriftung']],
    ['pictureProcess', ['Picture process', 'Bildprozess']],
    ['pictureHList', ['Horizontal picture list', 'Horizontale Bilderliste']],
  ]),
]

export const DIAGRAM_GROUPS: Readonly<Record<DiagramKind['group'], Words>> = {
  list: ['List', 'Liste'],
  process: ['Process', 'Prozess'],
  cycle: ['Cycle', 'Kreis'],
  hierarchy: ['Hierarchy', 'Hierarchie'],
  relation: ['Relationship', 'Beziehung'],
  matrix: ['Matrix', 'Matrix'],
  picture: ['Picture', 'Grafik'],
}

export const CHARTS: readonly (readonly [heading: Words, kinds: readonly (readonly [string, Words])[]])[] = [
  [['Column', 'Säule'], [['column', ['Clustered column', 'Gruppierte Säulen']], ['stackedColumn', ['Stacked column', 'Gestapelte Säulen']], ['percentColumn', ['100 % stacked column', 'Gestapelte Säulen (100 %)']]]],
  [['Line', 'Linie'], [['line', ['Line', 'Linie']], ['lineMarkers', ['Line with markers', 'Linie mit Datenpunkten']], ['stackedLine', ['Stacked line', 'Gestapelte Linie']]]],
  [['Pie', 'Kreis'], [['pie', ['Pie', 'Kreis']], ['doughnut', ['Doughnut', 'Ring']]]],
  [['Bar', 'Balken'], [['bar', ['Clustered bar', 'Gruppierte Balken']], ['stackedBar', ['Stacked bar', 'Gestapelte Balken']], ['percentBar', ['100 % stacked bar', 'Gestapelte Balken (100 %)']]]],
  [['Area', 'Fläche'], [['area', ['Area', 'Fläche']], ['stackedArea', ['Stacked area', 'Gestapelte Fläche']]]],
  [['X Y and radar', 'Punkt und Netz'], [['scatter', ['Scatter', 'Punkt (XY)']], ['bubble', ['Bubble', 'Blase']], ['radar', ['Radar', 'Netz']], ['filledRadar', ['Filled radar', 'Gefülltes Netz']]]],
  [['Statistics', 'Statistik'], [['histogram', ['Histogram', 'Histogramm']], ['pareto', ['Pareto', 'Pareto']], ['boxWhisker', ['Box and whisker', 'Kastengrafik']], ['waterfall', ['Waterfall', 'Wasserfall']]]],
  [['More', 'Weitere'], [['combo', ['Combo', 'Kombi']], ['funnel', ['Funnel', 'Trichter']], ['treemap', ['Treemap', 'Treemap']], ['sunburst', ['Sunburst', 'Sunburst']]]],
]

export const chartWords = (kind: string): Words => CHARTS.flatMap(([, kinds]) => kinds).find(([name]) => name === kind)?.[1] ?? ['Chart', 'Diagramm']
