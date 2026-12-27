import { colour, number, select, text, textarea, when } from '@a-cloud/ui/surface'
import { speakerOf, type Speak } from '../core/words.ts'
import { takeTool, type Frame, type Host, type Writer } from './host.ts'
import type { Layout } from './imposing.ts'
import { ranges, spansOf } from './layout.ts'
import { keepPlan, lengthOf, planOf, ratioOf, UNITS, type Units } from './measuring.ts'
import type { Bookmark, Goal } from './model.ts'
import type { Picked } from './picked.ts'
import { printed, type Order } from './print.ts'
import { stemOf } from './stem.ts'

const MEGABYTE = 1_000_000
const LONGEST_ADDRESS = 2000
const SMALLEST_LENGTH = 0.001
const ADDRESS = /^(https?:\/\/|mailto:)\S+\w/

type Which = 'all' | 'this' | 'some'

const sayOf = (host: Host): Speak => speakerOf(host.surface.theme.locale)
const pagesOf = (host: Host): number => host.session.store.get().view.pages.length

function beginnings(bookmarks: readonly Bookmark[]): number[] {
  const pages = bookmarks.flatMap(({ to }) => (to && 'page' in to && to.page > 0 ? [to.page] : []))
  return [...new Set(pages)].sort((a, b) => a - b)
}

export async function askSplit(host: Host): Promise<void> {
  const { surface, session, saving, frame, file } = host
  const say = sayOf(host)
  const count = pagesOf(host)
  const before = beginnings(session.store.get().view.bookmarks)
  const ways = {
    every: say(['After a number of pages', 'Nach einer Zahl von Seiten']),
    bytes: say(['By size', 'Nach Größe']),
    ...(before.length > 0 ? { bookmarks: say(['At the bookmarks', 'An den Lesezeichen']) } : {}),
  } as Record<'every' | 'bytes' | 'bookmarks', string>
  const answer = await surface.dialog({
    title: say(['Split into files', 'In Dateien aufteilen']),
    description: say([`This file has ${count} pages.`, `Diese Datei hat ${count} Seiten.`]),
    confirm: say(['Split', 'Aufteilen']),
    fields: {
      way: select(say(['Split', 'Teilen']), ways),
      every: when({ field: 'way', is: 'every' }, number(say(['Pages in each file', 'Seiten je Datei']), { value: 1, least: 1, most: count - 1, required: true })),
      size: when({ field: 'way', is: 'bytes' }, number(say(['Size of each file at most', 'Größe je Datei höchstens']), { value: 5, least: 1, unit: 'MB', required: true })),
    },
  })
  if (!answer) return
  const { every, size } = answer.values
  frame.set({ told: say(['The files are being made …', 'Die Dateien werden erstellt …']) })
  const parts = await session.split(every !== undefined ? { every } : size !== undefined ? { bytes: size * MEGABYTE } : { before })
  if (parts) await saving.export(parts.map((bytes, at) => ({ name: `${stemOf(file.name)} ${at + 1}.pdf`, bytes })), session.refuse)
}

export async function askSwap(host: Host, picked: Picked, pages: readonly number[]): Promise<void> {
  const say = sayOf(host)
  const old = spansOf(pages)
  const [english, german] = pages.length === 1 ? [`Page ${old} is replaced by a page of “${picked.name}”.`, `Seite ${old} wird durch eine Seite aus „${picked.name}“ ersetzt.`] : [`Pages ${old} are replaced by as many pages of “${picked.name}”.`, `Die Seiten ${old} werden durch ebenso viele Seiten aus „${picked.name}“ ersetzt.`]
  const answer = await host.surface.dialog({
    title: say(['Replace pages', 'Seiten ersetzen']),
    description: say([`${english} Comments, links and form fields stay where they are.`, `${german} Kommentare, Verweise und Formularfelder bleiben an ihrem Platz.`]),
    confirm: say(['Replace', 'Ersetzen']),
    fields: { from: number(say(['First page to take', 'Erste Seite, die genommen wird']), { value: 1, least: 1, required: true }) },
  })
  if (answer) await host.session.act({ on: 'sheet', do: 'swap', pages, name: picked.name, from: answer.values.from - 1 }, picked.bytes)
}

export async function askOpening(host: Host, url: string): Promise<void> {
  const say = sayOf(host)
  const answer = await host.surface.dialog({
    title: say(['This link leads to the web', 'Dieser Verweis führt ins Netz']),
    description: say(['Look at the address before you open it. A PDF can show one thing and lead to another.', 'Sieh dir die Adresse an, bevor du sie öffnest. Ein PDF kann das eine zeigen und zum anderen führen.']),
    confirm: say(['Open address', 'Adresse öffnen']),
    fields: { address: textarea(say(['Address', 'Adresse']), { value: url, required: true }) },
  })
  if (answer) await host.surface.open(answer.values.address.trim()).catch(() => host.frame.set({ told: say(['This address could not be opened.', 'Diese Adresse ließ sich nicht öffnen.']) }))
}

type Wanted = { url: string } | { page: number }

const wantedOf = (to: Goal | undefined): Wanted => (to && 'page' in to ? { page: to.page } : { url: to && 'url' in to ? to.url : 'https://' })

export async function askGoal(host: Host, writer: NonNullable<Writer>): Promise<void> {
  const say = sayOf(host)
  const { link } = writer
  const count = pagesOf(host)
  const ask = async (before: Wanted, isWrong: boolean): Promise<Wanted | null> => {
    const answer = await host.surface.dialog({
      title: say(['Where does the link lead?', 'Wohin führt der Verweis?']),
      confirm: say(link ? ['Change', 'Ändern'] : ['Add', 'Hinzufügen']),
      ...(isWrong ? { errors: { address: say(['Write the whole address, for example https://example.com', 'Schreib die ganze Adresse, zum Beispiel https://example.com']) } } : {}),
      fields: {
        way: select(say(['Goal', 'Ziel']), { url: say(['Web or mail address', 'Web- oder Mailadresse']), page: say(['Page of this file', 'Seite dieser Datei']) }, { value: 'page' in before ? 'page' : 'url' }),
        address: when({ field: 'way', is: 'url' }, text(say(['Address', 'Adresse']), { value: 'url' in before ? before.url : 'https://', maxLength: LONGEST_ADDRESS })),
        page: when({ field: 'way', is: 'page' }, number(say(['Page', 'Seite']), { value: 'page' in before ? before.page + 1 : 1, least: 1, most: count, required: true })),
      },
    })
    if (!answer) return null
    const { address = '', page } = answer.values
    if (page !== undefined) return { page: page - 1 }
    const wanted = { url: address.trim() }
    return ADDRESS.test(wanted.url) ? wanted : ask(wanted, true)
  }
  const to = await ask(wantedOf(link?.to), false)
  if (!to) return
  await host.session.act(link ? { on: 'content', do: 'changeLink', page: link.page, index: link.index, to } : { on: 'content', do: 'addLink', page: writer.page, area: writer.box, to })
}

export async function askGauge(host: Host): Promise<void> {
  const { surface, frame } = host
  const say = sayOf(host)
  const paper = lengthOf(frame.get().path?.points ?? [])
  const units = Object.fromEntries(Object.keys(UNITS).map((name) => [name, name])) as Record<Units, string>
  const answer = await surface.dialog({
    title: say(['How long is this really?', 'Wie lang ist das wirklich?']),
    confirm: say(['Set the scale', 'Maßstab setzen']),
    columns: 2,
    fields: {
      real: number(say(['Real length', 'Wirkliche Länge']), { least: SMALLEST_LENGTH, step: SMALLEST_LENGTH, required: true }),
      unit: select(say(['Unit', 'Einheit']), units, { value: planOf(frame.get()).unit }),
    },
  })
  frame.set({ path: null })
  const ratio = answer ? ratioOf(paper, answer.values.real, answer.values.unit) : 0
  if (!answer || ratio === 0) return
  keepPlan(host, { ratio, unit: answer.values.unit })
  takeTool(host, 'distance')
  const shown = new Intl.NumberFormat(say(['en', 'de']), { maximumFractionDigits: 1 }).format(ratio)
  frame.set({ told: say([`The scale is now 1 : ${shown}.`, `Der Maßstab ist jetzt 1 : ${shown}.`]) })
}

type Printing = { which: Which; pages?: string; layout: Layout }

export function printOrder({ which, pages = '', layout }: Printing, here: number, count: number): Order | null {
  if (which === 'all') return { pages: Array.from({ length: count }, (_, page) => page), layout }
  if (which === 'this') return { pages: [here], layout }
  const chosen = ranges(pages, count)
  return chosen && { pages: chosen, layout }
}

async function printOrdered(host: Host, order: Order): Promise<void> {
  const { frame } = host
  const stop = new AbortController()
  const tell = (done: number) => frame.set({ printing: { done, of: order.pages.length, stop: () => stop.abort() } })
  tell(0)
  try {
    await printed(host, order, tell, stop.signal)
  } finally {
    frame.set({ printing: null })
  }
}

export async function askPrinting(host: Host, wish: Printing = { which: 'all', layout: 'one' }, isWrong = false): Promise<void> {
  const { surface, frame } = host
  if (frame.get().printing) return
  const say = sayOf(host)
  const count = pagesOf(host)
  const answer = await surface.dialog({
    title: say(['Print', 'Drucken']),
    confirm: say(['Print', 'Drucken']),
    ...(isWrong ? { errors: { pages: say([`Write pages between 1 and ${count}, for example 1-3, 8.`, `Schreib Seiten zwischen 1 und ${count}, zum Beispiel 1-3, 8.`]) } } : {}),
    fields: {
      which: select(say(['Which pages', 'Welche Seiten']), { all: say(['All pages', 'Alle Seiten']), this: say(['This page', 'Diese Seite']), some: say(['Chosen pages', 'Gewählte Seiten']) }, { value: wish.which }),
      pages: when({ field: 'which', is: 'some' }, text(say(['Pages, for example 1-3, 8', 'Seiten, zum Beispiel 1-3, 8']), { value: wish.pages ?? '', required: true })),
      layout: select(say(['On one side of the paper', 'Auf einer Seite des Papiers']), {
        one: say(['One page', 'Eine Seite']),
        two: say(['Two pages side by side', 'Zwei Seiten nebeneinander']),
        four: say(['Four pages', 'Vier Seiten']),
        booklet: say(['Booklet to fold: both sides, flip on the short edge', 'Heft zum Falten: beidseitig, über die kurze Seite wenden']),
      }, { value: wish.layout }),
    },
  })
  if (!answer) return
  const order = printOrder(answer.values, frame.get().page, count)
  return order ? printOrdered(host, order) : askPrinting(host, answer.values, true)
}

export async function colourFrom(host: Host, value: string | undefined): Promise<string | null> {
  const say = sayOf(host)
  const answer = await host.surface.dialog({ title: say(['Colour', 'Farbe']), confirm: say(['Take it', 'Übernehmen']), fields: { colour: colour(say(['Colour', 'Farbe']), { required: true, ...(value ? { value } : {}) }) } })
  return answer?.values.colour ?? null
}

export function startAsking(host: Host): () => void {
  const { frame } = host
  let last: Pick<Frame, 'writer' | 'dialog'> = { writer: null, dialog: null }
  const look = () => {
    const { writer, dialog } = frame.get()
    const before = last
    last = { writer, dialog }
    if (dialog === 'gauge' && before.dialog !== 'gauge') return void askGauge(host).finally(() => frame.set({ dialog: null }))
    if (writer?.tool !== 'link' || writer === before.writer) return
    void askGoal(host, writer).finally(() => frame.get().writer === writer && frame.set({ writer: null }))
  }
  return frame.subscribe(look)
}
