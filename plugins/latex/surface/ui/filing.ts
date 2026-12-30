import { text as field } from '@a-cloud/ui/surface'
import { said, type Words } from '../core/words.ts'
import type { Entry } from '../core/given.ts'
import type { Around } from './around.ts'
import { convert, isWord } from './converting.ts'
import { unpack } from './unpacking.ts'
import { folderOf, joinedPath, nameOf } from './tree.ts'

const MOST_AT_ONCE = 20

export class Filing {
  private readonly around: Around

  constructor(around: Around) {
    this.around = around
  }

  private say(words: Words): string {
    return said(words, this.around.work.surface.theme.locale)
  }

  private send(wish: Record<string, string | boolean | string[]>): void {
    this.around.work.surface.send('entry', wish)
  }

  async add(isFolder: boolean, beside: Entry | undefined): Promise<void> {
    const { surface } = this.around.work
    const answer = await surface.dialog({
      title: this.say(isFolder ? ['New folder', 'Neuer Ordner'] : ['New file', 'Neue Datei']),
      confirm: this.say(['Create', 'Anlegen']),
      fields: { name: field(this.say(['Name', 'Name']), { required: true, maxLength: 200, example: isFolder ? this.say(['chapters', 'kapitel']) : 'method.tex' }) },
    })
    const name = answer?.values.name.trim()
    if (!name) return
    const path = joinedPath(folderOf(beside), isFolder || /\.[^/.]+$/.test(name) ? name : `${name}.tex`)
    this.send({ kind: 'add', path, folder: isFolder })
  }

  async rename(entry: Entry): Promise<void> {
    const answer = await this.around.work.surface.dialog({
      title: this.say(['Rename or move', 'Umbenennen oder verschieben']),
      description: this.say(['A slash puts it into a folder, as in chapters/method.tex.', 'Ein Schrägstrich legt es in einen Ordner, wie in kapitel/methode.tex.']),
      confirm: this.say(['Save', 'Speichern']),
      fields: { path: field(this.say(['Name', 'Name']), { value: entry.path, required: true, maxLength: 500 }) },
    })
    const path = answer?.values.path.trim()
    if (path && path !== entry.path) this.send({ kind: 'rename', id: entry.id, path })
  }

  async remove(entry: Entry): Promise<void> {
    const isFolder = entry.kind === 'folder'
    const answer = await this.around.work.surface.dialog({
      title: this.say([`Delete “${nameOf(entry.path)}”?`, `„${nameOf(entry.path)}“ löschen?`]),
      description: isFolder ? this.say(['Everything in this folder goes with it.', 'Alles in diesem Ordner geht mit.']) : '',
      confirm: this.say(['Delete', 'Löschen']),
      danger: true,
      fields: {},
    })
    if (!answer) return
    await this.around.work.room.still()
    this.send({ kind: 'remove', id: entry.id })
  }

  async turned(entry: Entry): Promise<void> {
    await convert(this.around, entry, folderOf(entry))
  }

  async unpacked(entry: Entry): Promise<void> {
    await unpack(this.around, entry, true)
  }

  async bring(given: readonly File[], folder: string): Promise<void> {
    const files = given.filter(({ name }) => !isWord(name))
    const { work, tell } = this.around
    const uploads: string[] = []
    try {
      for (const file of files.slice(0, MOST_AT_ONCE)) uploads.push(await work.surface.upload(file.name, file))
      if (uploads.length > 0) this.send({ kind: 'files', path: folder, uploads })
      if (files.length > MOST_AT_ONCE) tell(this.say([`Only the first ${MOST_AT_ONCE} files were taken. Bring the others afterwards.`, `Nur die ersten ${MOST_AT_ONCE} Dateien wurden übernommen. Bring die anderen danach.`]))
      for (const file of given.filter(({ name }) => isWord(name))) await convert(this.around, file, folder)
    } catch {
      tell(this.say(['The files could not be sent. Try again.', 'Die Dateien ließen sich nicht übertragen. Versuch es noch einmal.']))
    }
  }

  async pdf(): Promise<void> {
    const { work, runner } = this.around
    const { pdf } = runner.state.get()
    if (pdf) await work.surface.download(`${work.seen.get().title}.pdf`, new Blob([pdf], { type: 'application/pdf' })).catch(() => undefined)
  }

  async keep(): Promise<void> {
    const { work, runner, tell } = this.around
    const { pdf } = runner.state.get()
    if (!pdf) return tell(this.say(['There is no finished page yet. Typeset first.', 'Es gibt noch keine fertige Seite. Setze zuerst.']))
    try {
      work.surface.send('pdf', await work.surface.upload(`${work.seen.get().title}.pdf`, new Blob([pdf], { type: 'application/pdf' })))
    } catch {
      tell(this.say(['The PDF could not be sent. Try again.', 'Das PDF ließ sich nicht übertragen. Versuch es noch einmal.']))
    }
  }

  main(entry: Entry): void {
    this.around.work.surface.send('main', entry.path)
  }
}

export const hasFiles = (data: DataTransfer | null): boolean => [...(data?.types ?? [])].includes('Files')
