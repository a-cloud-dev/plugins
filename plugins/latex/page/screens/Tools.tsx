import { Ribbon, useT, type RibbonControl, type RibbonSmall, type RibbonTab } from '@a-cloud/ui'
import type { Here } from './heard.ts'

type T = ReturnType<typeof useT>
type Props = { label: string; here: Here; mayWrite: boolean; onCommand: (command: { id: string; value?: string | undefined }) => void }

const HEADINGS = ['text', 'chapter', 'section', 'subsection', 'subsubsection', 'paragraph'] as const
const SQUARES = { columns: 8, rows: 8 }

const words = (t: T): RibbonSmall[][] => [
  [{ kind: 'select', id: 'heading', label: t('tool.heading'), width: 'wide', options: HEADINGS.map((value) => ({ value, label: t(`tool.${value}`) })) }],
  [
    { kind: 'toggle', id: 'bold', label: t('tool.bold'), icon: 'bold', shortcut: t('tool.bold.keys') },
    { kind: 'toggle', id: 'italic', label: t('tool.italic'), icon: 'italic', shortcut: t('tool.italic.keys') },
    { kind: 'toggle', id: 'itemize', label: t('tool.itemize'), icon: 'list-bulleted' },
    { kind: 'toggle', id: 'enumerate', label: t('tool.enumerate'), icon: 'list-numbered' },
  ],
]

const things = (t: T): RibbonControl[] => [
  { kind: 'button', id: 'picture', label: t('tool.picture'), icon: 'picture', size: 'large' },
  { kind: 'menu', id: 'table', label: t('tool.table'), icon: 'table', size: 'large', squares: SQUARES },
  { kind: 'menu', id: 'formula', label: t('tool.formula'), icon: 'function', size: 'large', menu: [{ id: 'line', label: t('tool.formula.line') }, { id: 'own', label: t('tool.formula.own') }, { id: 'symbols', label: t('bar.symbols') }] },
]

const pointers = (t: T): RibbonControl[] => [
  { kind: 'button', id: 'cite', label: t('tool.cite'), icon: 'citation', size: 'large' },
  { kind: 'button', id: 'ref', label: t('tool.ref'), icon: 'bookmark', size: 'large' },
  { kind: 'button', id: 'note', label: t('tool.note'), icon: 'footnote', size: 'large' },
  { kind: 'button', id: 'link', label: t('tool.link'), icon: 'link', size: 'large' },
]

const tabsOf = (t: T): RibbonTab[] => [
  {
    id: 'write',
    label: t('tool.write'),
    groups: [
      { id: 'words', label: t('tool.words'), icon: 'styles', shrink: 3, controls: [{ kind: 'rows', rows: words(t) }] },
      { id: 'things', label: t('tool.insert'), icon: 'picture', shrink: 2, controls: things(t) },
      { id: 'pointers', label: t('tool.pointers'), icon: 'citation', shrink: 1, controls: pointers(t) },
    ],
  },
]

export function Tools({ label, here, mayWrite, onCommand }: Props) {
  const t = useT()
  const disabled = !mayWrite
  const values = {
    heading: { value: here.heading, disabled },
    bold: { pressed: here.bold, disabled },
    italic: { pressed: here.italic, disabled },
    itemize: { pressed: here.list === 'itemize', disabled },
    enumerate: { pressed: here.list === 'enumerate', disabled },
  }
  return <Ribbon label={label} tabs={tabsOf(t)} values={values} onCommand={onCommand} />
}
