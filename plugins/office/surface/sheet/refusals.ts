import type { Words } from '../core/words.ts'

const PROTECTED: Words = ['The sheet is protected. Unprotect it on the Review tab first.', 'Das Blatt ist geschützt. Hebe den Schutz zuerst unter „Überprüfen“ auf.']
const EDGE: Words = ['There is no room: filled cells would be pushed off the sheet.', 'Dafür ist kein Platz: Gefüllte Zellen würden aus dem Blatt geschoben.']

const LARGE: Words = ['That is too many cells at once. Select only the cells you need.', 'Das sind zu viele Zellen auf einmal. Markiere nur die Zellen, die du brauchst.']

const TAKEN = "There's already data in"

const REASONS: readonly (readonly [start: string, words: Words])[] = [
  ['selection too large', LARGE],
  ['range too large', LARGE],
  ['The workbook is protected', ['The workbook is protected. Remove the protection on the Review tab first.', 'Die Arbeitsmappe ist geschützt. Hebe den Schutz zuerst unter „Überprüfen“ auf.']],
  ['The cell or chart you', PROTECTED],
  ["The cell you're trying", PROTECTED],
  ['The cell you are trying', PROTECTED],
  ["You can't change cell protection", PROTECTED],
  ['The sheet is protected', PROTECTED],
  ['To prevent possible loss of data', EDGE],
  [TAKEN, ['There is data where the PivotTable needs room. Move it or choose another place.', 'Wo die PivotTable Platz braucht, stehen schon Daten. Verschiebe sie oder wähle einen anderen Ort.']],
  ['select a value cell in a PivotTable', ['Select a cell with a value of the PivotTable.', 'Wähle in der PivotTable eine Zelle mit einem Wert.']],
  ['The password you supplied', ['The password is wrong.', 'Das Kennwort stimmt nicht.']],
  ['Select data for the chart', ['Select the cells with the numbers first.', 'Markiere zuerst die Zellen mit den Zahlen.']],
  ['The name that you entered', ['This name does not work: start with a letter and use no spaces.', 'Dieser Name geht nicht: Beginne mit einem Buchstaben und verwende keine Leerzeichen.']],
  ["The name isn't valid", ['This name does not work.', 'Dieser Name geht nicht.']],
  ['The name entered already exists', ['This name is taken. Choose another one.', 'Diesen Namen gibt es schon. Wähle einen anderen.']],
  ['The place for the sparklines', ['The location needs one cell for each row or column of the data, side by side in one row or column.', 'Der Positionsbereich braucht für jede Zeile oder Spalte der Daten eine Zelle, nebeneinander in einer Zeile oder Spalte.']],
  ["Reference isn't valid", ['There is no such area. Write it like B2:D8.', 'Diesen Bereich gibt es nicht. Schreibe ihn wie B2:D8.']],
  ["The reference isn't valid", ['Choose a cell in a list with headings.', 'Wähle eine Zelle in einer Liste mit Überschriften.']],
  ['Input cell reference', ['Name one cell, like B2.', 'Nenne eine einzelne Zelle, wie B2.']],
  ['the text has changed', ['Someone changed this text in the meantime. Look at it again.', 'Jemand hat diesen Text inzwischen geändert. Sieh ihn dir noch einmal an.']],
  ['what is commented on is gone', ['This cell was deleted.', 'Diese Zelle wurde gelöscht.']],
  ['Nothing to paste', ['Copy something first.', 'Kopiere zuerst etwas.']],
  ['No cells were found', ['There are no such cells.', 'Solche Zellen gibt es hier nicht.']],
  ['No precedent cells', ['This cell takes no values from other cells.', 'Diese Zelle bezieht ihre Werte von keiner anderen Zelle.']],
  ['No dependent cells', ['No formula uses this cell.', 'Keine Formel verwendet diese Zelle.']],
  ['No sheets are hidden', ['No sheet is hidden.', 'Es ist kein Blatt ausgeblendet.']],
  ["This action won't work on multiple", ['This works with one area only.', 'Das geht nur mit einem einzelnen Bereich.']],
  ["This operation isn't allowed: it would shift", ['This would tear a table apart.', 'Das würde eine Tabelle auseinanderreißen.']],
  ["Multi-cell array formulas aren't", ['A formula with several results does not fit inside a table.', 'Eine Formel mit mehreren Ergebnissen passt nicht in eine Tabelle.']],
  ['A workbook must contain at least one', ['One sheet has to stay visible.', 'Ein Blatt muss sichtbar bleiben.']],
  ["A table can't overlap another", ['There is already a table here.', 'Hier ist schon eine Tabelle.']],
  ["A table can't overlap merged", ['Merged cells do not fit into a table. Split them first.', 'Verbundene Zellen passen nicht in eine Tabelle. Löse sie zuerst.']],
  ["A table can't overlap a Pivot", ['There is already a pivot table here.', 'Hier ist schon eine Pivot-Tabelle.']],
  ["You can't merge cells in a table", ['Cells of a table cannot be merged.', 'Zellen einer Tabelle lassen sich nicht verbinden.']],
  ['To do this, all the merged cells', ['For this, all merged cells must have the same size.', 'Dafür müssen alle verbundenen Zellen gleich groß sein.']],
  ['Cannot change part of a merged', ['Part of a merged cell cannot be changed on its own.', 'Ein Teil einer verbundenen Zelle lässt sich nicht allein ändern.']],
  ['We looked at all the data', ['There is no pattern to continue. Fill in one or two examples first.', 'Hier ist kein Muster zu erkennen. Trage zuerst ein oder zwei Beispiele ein.']],
  ["There's a problem with this formula", ['Something is missing in this formula. Check brackets and separators.', 'In dieser Formel stimmt etwas nicht. Prüfe Klammern und Trennzeichen.']],
  ["There's no room", ['There is no room next to it. Clear some cells first.', 'Daneben ist kein Platz. Leere zuerst ein paar Zellen.']],
  ['The cells next to the selection', ['The cells next to it are filled. Clear them first.', 'Die Zellen daneben sind gefüllt. Leere sie zuerst.']],
  ['The copied cells don', ['The copied cells do not fit here.', 'Die kopierten Zellen passen hier nicht hin.']],
  ["The cut cells and the paste area", ['Choose one cell to paste the cut cells.', 'Wähle zum Einfügen der ausgeschnittenen Zellen eine einzelne Zelle.']],
  ['Cut cells can only be pasted', ['Cut cells can only be pasted as they are. Copy them instead.', 'Ausgeschnittene Zellen lassen sich nur unverändert einfügen. Kopiere sie stattdessen.']],
  ['Linear Trend and Growth', ['A trend needs a number in every first cell.', 'Ein Trend braucht in jeder Ausgangszelle eine Zahl.']],
  ['The fill is too large', ['That is too much at once.', 'Das ist zu viel auf einmal.']],
  ['That selection is too large', ['That is too much at once.', 'Das ist zu viel auf einmal.']],
  ['Cell must contain a formula', ['The target cell needs a formula.', 'Die Zielzelle braucht eine Formel.']],
  ['Cell must contain a value', ['The changing cell needs a number, not a formula.', 'Die veränderbare Zelle braucht eine Zahl, keine Formel.']],
  ['The objective cell must contain', ['The target cell needs a formula.', 'Die Zielzelle braucht eine Formel.']],
  ['The cell has no formula', ['There is no formula in this cell.', 'In dieser Zelle steht keine Formel.']],
  ['The timeline', ['The dates must follow each other at the same distance.', 'Die Zeitpunkte müssen gleichmäßig aufeinander folgen.']],
  ['There are no values to forecast', ['There are no numbers to forecast from.', 'Es gibt keine Zahlen für eine Prognose.']],
  ['Select a timeline column', ['Choose a column with dates and one with numbers.', 'Wähle eine Spalte mit Daten und eine mit Zahlen.']],
  ['PivotTable field name already', ['A field with this name already exists.', 'Ein Feld mit diesem Namen gibt es schon.']],
  ['The field you are moving', ['This field does not fit into that area.', 'Dieses Feld passt nicht in diesen Bereich.']],
  ['Add a field to the Values area', ['Give the pivot table values and rows first.', 'Gib der Pivot-Tabelle zuerst Werte und Zeilen.']],
  ['A scenario named', ['A scenario with this name already exists.', 'Ein Szenario mit diesem Namen gibt es schon.']],
  ['Cannot group that selection', ['This selection cannot be grouped.', 'Diese Auswahl lässt sich nicht gruppieren.']],
  ['Column width must', ['A column can be 0 to 255 characters wide.', 'Eine Spalte kann 0 bis 255 Zeichen breit sein.']],
  ['Row height must', ['A row can be 0 to 409 points high.', 'Eine Zeile kann 0 bis 409 Punkt hoch sein.']],
  ['A source reference overlaps', ['The result would cover its own source.', 'Das Ergebnis würde die eigene Quelle überdecken.']],
]

const OTHER: Words = ['That does not work here.', 'Das geht an dieser Stelle nicht.']

export const isTaken = (text: string): boolean => text.startsWith(TAKEN)

export function refusal(text: string): Words {
  const plain = text.replace(/^command `[^`]*` is not available right now: |^invalid parameters for `[^`]*`: |^confirm: /, '')
  return REASONS.find(([start]) => plain.startsWith(start))?.[1] ?? [plain || OTHER[0], OTHER[1]]
}
