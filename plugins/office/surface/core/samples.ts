export const german = (): boolean => document.documentElement.lang.startsWith('de')

export const chartStart = (kind: string, german: boolean) => {
  const single = ['pie', 'doughnut', 'funnel', 'waterfall', 'treemap', 'sunburst', 'histogram', 'pareto'].includes(kind)
  const quarter = german ? ['1. Quartal', '2. Quartal', '3. Quartal', '4. Quartal'] : ['Quarter 1', 'Quarter 2', 'Quarter 3', 'Quarter 4']
  const row = (at: number, values: readonly number[]) => ({ name: german ? `Datenreihe ${at}` : `Series ${at}`, values })
  return { title: german ? 'Diagrammtitel' : 'Chart title', categories: quarter, series: single ? [row(1, [8.2, 3.2, 1.4, 1.2])] : [row(1, [4.3, 2.5, 3.5, 4.5]), row(2, [2.4, 4.4, 1.8, 2.8]), row(3, [2, 2, 3, 5])] }
}

type Item = string | { text: string; level: number }
const under = (level: number, ...texts: string[]): Item[] => texts.map((text) => ({ text, level }))
const FOUR = ['Planen', 'Bauen', 'Testen', 'Ausliefern']
const GERMAN_ITEMS: Readonly<Record<string, readonly Item[]>> = {
  basicList: ['Ideen', 'Notizen', 'Entwürfe', 'Korrekturen', 'Endfassung'],
  process: FOUR,
  cycle: FOUR,
  hierarchy: [...under(0, 'Leitung'), ...under(1, 'Gestaltung'), ...under(2, 'Skizzen'), ...under(1, 'Umsetzung'), ...under(2, 'Code', 'Tests')],
  pyramid: ['Menschen', 'Abläufe', 'Werkzeuge'],
  venn: ['Menschen', 'Abläufe', 'Werkzeuge'],
  radial: [...under(0, 'Ziel'), ...under(1, ...FOUR)],
  matrix: ['Stärken', 'Schwächen', 'Chancen', 'Risiken'],
}

export const diagramStart = (layout: string, inGerman: boolean) => (inGerman ? { items: GERMAN_ITEMS[layout] } : {})
export const yourText = (inGerman: boolean): string => (inGerman ? 'Dein Text' : 'Your text')
