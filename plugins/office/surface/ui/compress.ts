import type { Params, Session } from '../core/session.ts'
import { speakerOf, type Words } from '../core/words.ts'
import { check, choice } from './fields.ts'
import type { FormSpec } from './FormDialog.tsx'

interface Compressed {
  readonly left: number
}

const LEFT: Words = ['The cropped areas of at least one picture stay in the file, because its format cannot be cut.', 'Bei mindestens einem Bild bleiben die zugeschnittenen Bereiche in der Datei, weil sein Format sich nicht schneiden lässt.']

export const compressing = (session: Pick<Session, 'attempt'>, chosen: Params = {}): FormSpec => ({
  words: ['Compress pictures', 'Bilder komprimieren'],
  note: ['Earlier versions of the file still contain the cropped areas.', 'Frühere Versionen der Datei enthalten die zugeschnittenen Bereiche noch.'],
  start: { selected: true, deleteCropped: true, ppi: '220' },
  fields: [
    check('selected', ['Only this picture', 'Nur für dieses Bild übernehmen']),
    check('deleteCropped', ['Delete cropped areas', 'Zugeschnittene Bildbereiche löschen']),
    choice('ppi', ['Resolution', 'Auflösung'], [
      ['330', ['High (330 ppi)', 'Hoch (330 ppi)']],
      ['220', ['Print (220 ppi)', 'Druck (220 ppi)']],
      ['150', ['Web (150 ppi)', 'Web (150 ppi)']],
      ['96', ['E-mail (96 ppi)', 'E-Mail (96 ppi)']],
    ]),
  ],
  done: async ({ selected, deleteCropped, ppi }) => {
    const { value, refused } = await session.attempt<Compressed>('picture.compress', { ...chosen, all: !selected, deleteCropped, ppi: Number(ppi) })
    return refused ?? (value?.left ? speakerOf(document.documentElement.lang)(LEFT) : null)
  },
})
