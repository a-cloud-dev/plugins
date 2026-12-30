import { describe, expect, it } from 'vitest'
import { folderOf, fromRoot, logFromRoot, placesFromRoot, within } from '../../engine/worker/folder'

const through = async (bytes: BlobPart, way: CompressionStream | DecompressionStream) => new Uint8Array(await new Response(new Blob([bytes]).stream().pipeThrough(way)).arrayBuffer())

describe('a main file in a folder', () => {
  it('is typeset where it lies', () => {
    expect(folderOf('thesis/main.tex')).toBe('thesis/')
    expect(folderOf('main.tex')).toBe('')
    expect(within('thesis/main.aux', 'thesis/')).toBe('main.aux')
    expect(within('refs.bib', 'thesis/')).toBe('/w/refs.bib')
  })

  it('names its files from the root of the project', () => {
    expect(fromRoot('./part/one.tex', 'thesis/')).toBe('./thesis/part/one.tex')
    expect(fromRoot('../shared/style.sty', 'thesis/')).toBe('./shared/style.sty')
    expect(fromRoot('/w/refs.bib', 'thesis/')).toBe('./refs.bib')
  })

  it('says so in the log, and leaves the files of TeX alone', () => {
    const log = '(./main.tex (/t/tex/article.cls) (../shared/a.tex\n./main.tex:3: Undefined control sequence.'
    expect(logFromRoot(log, 'thesis/')).toBe('(./thesis/main.tex (/t/tex/article.cls) (./shared/a.tex\n./thesis/main.tex:3: Undefined control sequence.')
    expect(logFromRoot(log, '')).toBe(log)
  })

  it('finds the line again from the PDF, also with letters beyond English', async () => {
    const places = await through('SyncTeX Version:1\nInput:1:/w/Ärzte/../Über/ßtück.tex\nInput:2:/t/tex/article.cls\n', new CompressionStream('gzip'))
    const made = await placesFromRoot(places, 'Ärzte/')
    expect(new TextDecoder().decode(await through(new Uint8Array(made ?? []), new DecompressionStream('gzip')))).toBe('SyncTeX Version:1\nInput:1:/w/./Über/ßtück.tex\nInput:2:/t/tex/article.cls\n')
  })
})
