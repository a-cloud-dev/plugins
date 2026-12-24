import type { Texts } from './texts.ts'

export const releases: Texts = {
  publish: {
    copy: ['Copy release notes', 'Release Notes kopieren'],
    cut: ['Only the first 500 issues are shown.', 'Nur die ersten 500 Vorgänge werden gezeigt.'],
    date: ['Released on', 'Freigegeben am'],
    done: ['Done', 'Erledigt'],
    'failed.one': ['1 finished issue has a failed build', '1 erledigter Vorgang hat einen fehlgeschlagenen Build'],
    'failed.other': ['{n} finished issues have a failed build', '{n} erledigte Vorgänge haben einen fehlgeschlagenen Build'],
    keep: ['Leave them in this release', 'In diesem Release lassen'],
    late: ['The release date {date} has passed.', 'Das Releasedatum {date} ist vorbei.'],
    keys: ['With keys', 'Mit Schlüsseln'],
    move: ['Open issues', 'Offene Vorgänge'],
    moveTo: ['Move to {name}', 'Nach {name} verschieben'],
    none: ['Nothing is done yet.', 'Noch ist nichts erledigt.'],
    notes: ['Release notes', 'Release Notes'],
    notesHint: ['What is done, by type. Change it here before you copy it.', 'Was erledigt ist, nach Typ. Vor dem Kopieren lässt es sich hier ändern.'],
    'open.one': ['1 issue is still open.', '1 Vorgang ist noch offen.'],
    'open.other': ['{n} issues are still open.', '{n} Vorgänge sind noch offen.'],
    'pulls.one': ['1 finished issue has an open pull request', '1 erledigter Vorgang hat einen offenen Pull Request'],
    'pulls.other': ['{n} finished issues have an open pull request', '{n} erledigte Vorgänge haben einen offenen Pull Request'],
    show: ['Show', 'Anzeigen'],
    slipped: ['Slipped out', 'Herausgefallen'],
    slippedHint: ['These issues were once planned for this release.', 'Diese Vorgänge waren einmal für dieses Release geplant.'],
    title: ['Release {name}', '{name} freigeben'],
    undone: ['Open', 'Offen'],
  },
  version: {
    release: ['Release', 'Freigeben'],
    unrelease: ['Unrelease', 'Freigabe zurücknehmen'],
  },
}
