import type { Words } from '../core/words.ts'

const KNOWN: readonly (readonly [RegExp, Words])[] = [
  [/commented on is gone/i, ['What you commented on was deleted.', 'Die kommentierte Stelle wurde gelöscht.']],
  [/no background found/i, ['No even background can be found in this picture.', 'In diesem Bild ist kein einheitlicher Hintergrund zu finden.']],
  [/pixels is too large/i, ['This picture is too large. Compress it first.', 'Dieses Bild ist zu groß. Komprimiere es zuerst.']],
  [/nothing to regroup/i, ['There is no group to restore.', 'Es gibt keine Gruppe zum Wiederherstellen.']],
  [/copy shapes first/i, ['Copy an object first to paste it as a picture.', 'Kopiere zuerst ein Objekt, um es als Grafik einzufügen.']],
  [/no comments/i, ['There are no comments yet.', 'Es gibt noch keine Kommentare.']],
  [/isn't merged/i, ['This cell is not merged.', 'Diese Zelle ist nicht verbunden.']],
  [/insertion point/i, ['Click into a text first.', 'Klicke zuerst in einen Text.']],
  [/already at the top level/i, ['This point is already at the top level.', 'Dieser Punkt ist schon auf der obersten Ebene.']],
  [/Flip is not available/i, ['A diagram cannot be flipped. Choose another layout.', 'Eine Diagrammgrafik lässt sich nicht spiegeln. Wähle ein anderes Layout.']],
  [/select (a|one|some|the)? ?(shape|object|picture|table|chart)|nothing (is )?selected|no (shape|object)s? (is |are )?selected|needs a selection/i, ['Select an object first.', 'Wähle zuerst ein Objekt aus.']],
  [/text (box|to edit)|no text/i, ['Click into a text first.', 'Klicke zuerst in einen Text.']],
  [/locked/i, ['This object is locked. Unlock it in the selection pane.', 'Dieses Objekt ist gesperrt. Entsperre es im Auswahlbereich.']],
  [/select text or/i, ['Select a text or an object first.', 'Wähle zuerst einen Text oder ein Objekt aus.']],
  [/no animation to change/i, ['Choose an object with an animation first.', 'Wähle zuerst ein Objekt mit einer Animation aus.']],
  [/two or more|at least two|at least 2/i, ['Select at least two objects.', 'Wähle mindestens zwei Objekte aus.']],
  [/at least three|three or more/i, ['Select at least three objects.', 'Wähle mindestens drei Objekte aus.']],
  [/last (remaining )?slide|only slide/i, ['A presentation needs at least one slide.', 'Eine Präsentation braucht mindestens eine Folie.']],
  [/clipboard|nothing to paste/i, ['There is nothing to paste.', 'Es gibt nichts zum Einfügen.']],
  [/decode|not a picture|unsupported image|picture format/i, ['This picture cannot be read.', 'Dieses Bild kann nicht gelesen werden.']],
]

export function refusal(text: string): Words {
  const known = KNOWN.find(([pattern]) => pattern.test(text))
  return known?.[1] ?? ['That does not work here.', 'Das geht an dieser Stelle nicht.']
}
