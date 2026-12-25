import { cleaned } from './clean.ts'
import { leanEitherWay, leanOf, straightened } from './lean.ts'

type Api = {
  Init(folder: string, languages: string, mode: number): number
  SetImageFile(exif: number, angle: number): number
  SetSourceResolution(dots: number): void
  Recognize(monitor: null): number
  GetTSVText(page: number): string
  Clear(): void
}
type Module = { TessBaseAPI: new () => Api; FS: { mkdir(path: string): void; writeFile(path: string, bytes: Uint8Array): void } }
type Order = { id: number; method: string; args: unknown[] }

declare const TesseractCore: (options: object) => Promise<Module>

const FOLDER = '/models'
const LEARNED = 1
const DOTS = 300

type Read = { table: string; lean: number }

let core: Module | null = null
let api: Api | null = null

async function start(address: string): Promise<void> {
  const answer = await fetch(address)
  if (!answer.ok) throw new Error('the reader did not load')
  core = await TesseractCore({ wasmBinary: await answer.arrayBuffer(), print: () => undefined, printErr: () => undefined })
}

function learn(models: Record<string, Uint8Array>): void {
  if (!core) throw new Error('the reader did not load')
  core.FS.mkdir(FOLDER)
  for (const [name, bytes] of Object.entries(models)) core.FS.writeFile(`${FOLDER}/${name}.traineddata`, bytes)
  const made = new core.TessBaseAPI()
  if (made.Init(FOLDER, Object.keys(models).join('+'), LEARNED) !== 0) throw new Error('the reader did not load')
  api = made
}

function grey(picture: ImageBitmap, turn: number): { page: Uint8Array; width: number; height: number } {
  const lying = turn % 180 !== 0
  const [width, height] = lying ? [picture.height, picture.width] : [picture.width, picture.height]
  const canvas = new OffscreenCanvas(width, height).getContext('2d', { willReadFrequently: true })
  if (!canvas) throw new Error('the reader did not load')
  canvas.translate(width / 2, height / 2)
  canvas.rotate((turn * Math.PI) / 180)
  canvas.drawImage(picture, -picture.width / 2, -picture.height / 2)
  const { data } = canvas.getImageData(0, 0, width, height)
  const page = new Uint8Array(width * height)
  for (let from = 0, to = 0; from < data.length; from += 4, to += 1) page[to] = (data[from]! * 77 + data[from + 1]! * 151 + data[from + 2]! * 28) >> 8
  return { page: cleaned(page, width, height), width, height }
}

function level(picture: ImageBitmap, turn: number): { file: Uint8Array; lean: number } {
  const { page, width, height } = grey(picture, turn)
  const head = new TextEncoder().encode(`P5\n${width} ${height}\n255\n`)
  const file = new Uint8Array(head.length + page.length)
  const lean = leanOf(page, width, height)
  file.set(head)
  file.set(straightened(page, width, height, lean), head.length)
  return { file, lean }
}

function leaning(picture: ImageBitmap): number {
  const { page, width, height } = grey(picture, 0)
  picture.close()
  return leanEitherWay(page, width, height)
}

function read(picture: ImageBitmap, turn: number): Read {
  if (!core || !api) throw new Error('the reader did not load')
  const { file, lean } = level(picture, turn)
  core.FS.writeFile('/input', file)
  picture.close()
  if (api.SetImageFile(1, 0) !== 0) throw new Error('the page could not be read')
  api.SetSourceResolution(DOTS)
  if (api.Recognize(null) !== 0) throw new Error('the page could not be read')
  const table = api.GetTSVText(0)
  api.Clear()
  return { table, lean }
}

async function answer({ id, method, args }: Order): Promise<void> {
  try {
    const value =
      method === 'start'
        ? await start(args[0] as string)
        : method === 'learn'
          ? learn(args[0] as Record<string, Uint8Array>)
          : method === 'lean'
            ? leaning(args[0] as ImageBitmap)
            : read(args[0] as ImageBitmap, args[1] as number)
    postMessage({ id, value })
  } catch (cause) {
    const crashed = cause instanceof WebAssembly.RuntimeError || cause instanceof RangeError
    postMessage({ id, error: cause instanceof Error ? cause.message : String(cause), crashed })
  }
}

onmessage = ({ data }: MessageEvent<Order>) => void answer(data)
