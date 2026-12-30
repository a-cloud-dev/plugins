import { markdownText } from './markdown.ts'
import { wholeWords } from './whole.ts'
import { wordText, type Picture } from './word.ts'
import type { Asked, Made } from './asked.ts'

const answer = (made: Made | null) => postMessage(made, { transfer: made?.pictures.map(({ bytes }) => bytes.buffer) ?? [] })

function endingOf(bytes: Uint8Array): string {
  if (bytes[0] === 0x89 && bytes[1] === 0x50) return '.png'
  return bytes[0] === 0xff && bytes[1] === 0xd8 ? '.jpg' : ''
}

async function shown(picture: Picture): Promise<Picture | null> {
  const ending = endingOf(picture.bytes)
  if (ending) return { ...picture, name: `${picture.name}${ending}` }
  try {
    const drawn = await createImageBitmap(new Blob([picture.bytes], { type: picture.type }))
    const canvas = new OffscreenCanvas(drawn.width, drawn.height)
    canvas.getContext('2d')?.drawImage(drawn, 0, 0)
    const blob = await canvas.convertToBlob({ type: 'image/png' })
    return { name: `${picture.name}.png`, type: 'image/png', bytes: new Uint8Array(await blob.arrayBuffer()) }
  } catch {
    return null
  }
}

async function made({ bytes, isWord, folder, isPart, language, files }: Asked): Promise<Made> {
  const known = new Map(files.map((path) => [path.toLowerCase(), path]))
  const read = isWord
    ? await wordText(bytes, folder, isPart, shown, language)
    : { ...markdownText(new TextDecoder().decode(bytes), isPart, (address) => known.get(address.replace(/^\.\//, '').toLowerCase()) ?? null, language), pictures: [], lost: 0 }
  const { text, pictures, lost } = read
  return { words: isPart ? text.body : wholeWords(text, read.language), needs: text.needs, pictures, lost }
}

addEventListener('message', ({ data }: MessageEvent<Asked>) => {
  made(data).then(answer, () => answer(null))
})
