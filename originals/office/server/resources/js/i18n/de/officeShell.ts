import type { enOfficeShell } from '../en/officeShell'

export const deOfficeShell: Record<keyof typeof enOfficeShell, string> = {
  'office.shortcuts.general': 'Allgemein',
  'office.shortcuts.docs': 'Dokument',
  'office.shortcuts.sheets': 'Tabelle',
  'office.shortcuts.slides': 'Präsentation',
  'office.shortcuts.empty': 'Es gibt keine Tastenkürzel.',
  'office.versions.error': 'Der Versionsverlauf konnte nicht geladen werden.',
  'office.versions.retry': 'Erneut versuchen',
  'office.versions.list': 'Versionen',
  'office.versions.restoreTitle': 'Diese Version wiederherstellen?',
  'office.versions.restoreBody': 'Die Datei kehrt in den Stand vom {date} zurück. Der aktuelle Stand bleibt im Versionsverlauf erhalten.',
  'office.versions.restoreFailed': 'Die Version konnte nicht wiederhergestellt werden.',
  'office.print.failed': 'Drucken ist in diesem Browser nicht verfügbar.',
  'office.menubar.hint': 'Mit Alt oder F10 gelangst du zu den Menüs.',
}
