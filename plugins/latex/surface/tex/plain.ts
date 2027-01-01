import type { Words } from '../core/words.ts'
import type { Trouble } from './log.ts'

type Rule = readonly [RegExp, (found: readonly string[], near: string) => Words]

const commandIn = (near: string): string => /(\\[A-Za-z@]+|\\.)\s*$/.exec(near)?.[1] ?? ''

const RULES: Rule[] = [
  [
    /^Old letters with XeLaTeX$/,
    () => [
      'With XeLaTeX this line makes wrong letters: ß becomes SS, and others are missing. Remove the line, or choose pdfLaTeX in the settings.',
      'Mit XeLaTeX macht diese Zeile falsche Buchstaben: Aus ß wird SS, andere fehlen. Entferne die Zeile oder wähle in den Einstellungen pdfLaTeX.',
    ],
  ],
  [
    /^Undefined control sequence/,
    (_, near) => {
      const command = commandIn(near)
      return command
        ? [`The command ${command} is not known. Check the spelling, or load the package it comes from.`, `Den Befehl ${command} gibt es nicht. Prüfe die Schreibweise oder lade das Paket, aus dem er kommt.`]
        : ['A command is not known. Check the spelling, or load the package it comes from.', 'Einen Befehl gibt es nicht. Prüfe die Schreibweise oder lade das Paket, aus dem er kommt.']
    },
  ],
  [/Environment (\S+) undefined/, ([, name]) => [`The environment “${name}” is not known. Check the spelling, or load its package.`, `Die Umgebung „${name}“ gibt es nicht. Prüfe die Schreibweise oder lade ihr Paket.`]],
  [/\\begin\{(.*?)\}(?: on input line (\d+))? ended by \\end\{(.*?)\}/, ([, open, line, close]) => (open === 'document' ? [`\\end{${close}} has no beginning.`, `Zu \\end{${close}} fehlt der Anfang.`] : [`\\begin{${open}}${line ? ` in line ${line}` : ''} is closed by \\end{${close}}. Both names have to be the same.`, `\\begin{${open}}${line ? ` in Zeile ${line}` : ''} wird mit \\end{${close}} beendet. Beide Namen müssen gleich sein.`])],
  [/Unable to load picture or PDF file '(.*\.pdf)'/i, ([, name = '']) => [`XeLaTeX takes no PDF as a picture here, so “${name}” is missing. Choose pdfLaTeX in the settings, or use a PNG or JPEG.`, `XeLaTeX nimmt hier kein PDF als Bild, darum fehlt „${name}“. Wähle in den Einstellungen pdfLaTeX, oder nimm ein PNG oder JPEG.`]],
  [/Package graphics Error: Division by 0/, () => ['This picture has no size, as it could not be read.', 'Dieses Bild hat keine Größe, weil es nicht gelesen werden konnte.']],
  [/The font "([^"]+)" cannot be found/, ([, name]) => [`The font “${name}” is not part of this app. Put its file (.otf or .ttf) into the project and name that file, or choose another font.`, `Die Schrift „${name}“ ist nicht Teil dieser App. Lege ihre Datei (.otf oder .ttf) ins Projekt und nenne diese Datei, oder wähle eine andere Schrift.`]],
  [/Lua(?:La)?TeX is required|(?:requires?|needs?|only works with|must be (?:compiled|processed|run) (?:with|by|using)) Lua(?:HB)?(?:La)?TeX/i, () => ['This document needs LuaLaTeX. It is not part of this app; here are pdfLaTeX and XeLaTeX.', 'Dieses Dokument braucht LuaLaTeX. Das ist nicht Teil dieser App; hier gibt es pdfLaTeX und XeLaTeX.']],
  [/File `(.*?)' not found/, ([, name = '']) => (/\.(sty|cls)$/.test(name) ? [`${name} is not part of this app. Check the name, or put the file into the project.`, `${name} ist nicht Teil dieser App. Prüfe den Namen oder lege die Datei ins Projekt.`] : [`The file “${name}” is not in this project. Check its name and folder.`, `Die Datei „${name}“ ist nicht im Projekt. Prüfe Name und Ordner.`])],
  [/Missing \$ inserted/, () => ['Something here is only allowed in a formula. Put it between two $ signs, or write \\_ for a plain underscore.', 'Hier steht etwas, das nur in einer Formel geht. Setze es zwischen zwei $-Zeichen oder schreibe \\_ für einen einfachen Unterstrich.']],
  [/Extra \}, or forgotten (.*)/, () => ['There is a } too many, or a $ is missing before it.', 'Hier ist ein } zu viel, oder davor fehlt ein $.']],
  [/Too many \}'s/, () => ['There is a } too many.', 'Hier ist ein } zu viel.']],
  [/Missing \} inserted|File ended while scanning use of (.*?)\.?$/, () => ['A { is not closed. Look for the missing } here or above.', 'Ein { wird nicht geschlossen. Suche das fehlende } hier oder weiter oben.']],
  [/Paragraph ended before (\\\S+) was complete|Runaway argument/, ([, name]) => [`An empty line stands inside ${name ?? 'a command'}, most likely as a } is missing.`, `In ${name ?? 'einem Befehl'} steht eine leere Zeile, wahrscheinlich fehlt ein }.`]],
  [/Missing number, treated as zero/, () => ['A number is expected here.', 'Hier wird eine Zahl erwartet.']],
  [/Illegal unit of measure/, () => ['A length needs a unit, such as 2cm or 10pt.', 'Eine Länge braucht eine Einheit, etwa 2cm oder 10pt.']],
  [/Misplaced alignment tab character &/, () => ['& only works in a table or an aligned formula. Write \\& for the sign itself.', '& geht nur in einer Tabelle oder einer ausgerichteten Formel. Für das Zeichen selbst schreibe \\&.']],
  [/Extra alignment tab has been changed to \\cr/, () => ['This row has more cells than the table has columns.', 'Diese Zeile hat mehr Zellen, als die Tabelle Spalten hat.']],
  [/Misplaced \\noalign|Misplaced \\omit/, () => ['A line of the table stands in the wrong place. End the row before it with \\\\.', 'Eine Linie der Tabelle steht an der falschen Stelle. Beende die Zeile davor mit \\\\.']],
  [/There's no line here to end/, () => ['\\\\ stands where no line is. Leave an empty line for more room instead.', '\\\\ steht, wo keine Zeile ist. Lass für mehr Abstand lieber eine Zeile leer.']],
  [/Something's wrong--perhaps a missing \\item/, () => ['A list needs \\item before its text.', 'In einer Liste muss vor dem Text \\item stehen.']],
  [/Can be used only in preamble/, () => ['This belongs above \\begin{document}.', 'Das gehört vor \\begin{document}.']],
  [/Missing \\begin\{document\}/, () => ['There is text before \\begin{document}, or that line is missing.', 'Vor \\begin{document} steht Text, oder diese Zeile fehlt.']],
  [/Command (\\\S+) already defined/, ([, name]) => [`${name} exists already. Use \\renewcommand, or another name.`, `${name} gibt es schon. Nimm \\renewcommand oder einen anderen Namen.`]],
  [/Option clash for package (\S+?)\.?$/, ([, name]) => [`The package ${name} is loaded twice with different options.`, `Das Paket ${name} wird zweimal mit verschiedenen Optionen geladen.`]],
  [/Unknown option [`'](.*?)' for (?:package|class) [`'](.*?)'/, ([, option, name]) => [`${name} has no option “${option}”.`, `${name} kennt die Option „${option}“ nicht.`]],
  [/Unicode character (.) ?\(U\+(\w+)\)/, ([, sign, code]) => [`The sign ${sign} (U+${code}) cannot be set with pdfLaTeX here. Choose XeLaTeX in the settings, or write it as a command.`, `Das Zeichen ${sign} (U+${code}) kann pdfLaTeX hier nicht setzen. Wähle in den Einstellungen XeLaTeX oder schreibe es als Befehl.`]],
  [/Double (super|sub)script/, () => ['Two raised or lowered parts follow each other. Put braces around what belongs together, as in x^{a^b}.', 'Zwei Hoch- oder Tiefstellungen folgen aufeinander. Klammere, was zusammengehört, wie in x^{a^b}.']],
  [/Emergency stop|==> Fatal error|no legal \\end found|job aborted/, () => ['The typesetting stopped here. Correct the first error above; often \\end{document} or a } is missing.', 'Hier wurde abgebrochen. Behebe den ersten Fehler; oft fehlt \\end{document} oder ein }.']],
  [/shell escape|runsystem/, () => ['The document wants to start another program. That is not allowed here.', 'Das Dokument will ein anderes Programm starten. Das ist hier nicht erlaubt.']],
  [/capacity exceeded/, () => ['The document asks for more than TeX can hold, most likely as something calls itself without an end.', 'Das Dokument verlangt mehr, als TeX fassen kann. Wahrscheinlich ruft sich etwas endlos selbst auf.']],
  [/(?:Citation|Zitat) [`'](.*?)'.*undefined/, ([, name]) => [`There is no source “${name}” in the bibliography.`, `Die Quelle „${name}“ steht nicht im Literaturverzeichnis.`]],
  [/I didn't find a database entry for ['"“](.*?)['"”]/, ([, name]) => [`There is no source “${name}” in the bibliography.`, `Die Quelle „${name}“ steht nicht im Literaturverzeichnis.`]],
  [/Reference [`'](.*?)'.*undefined/, ([, name]) => [`There is no label “${name}”.`, `Die Marke „${name}“ gibt es nicht.`]],
  [/Label [`'](.*?)' multiply defined/, ([, name]) => [`The label “${name}” stands in several places.`, `Die Marke „${name}“ steht an mehreren Stellen.`]],
  [/^Overfull \((\S+?)pt/, ([, size]) => [`The line is ${Math.round(Number(size) * 0.3515)} mm too wide and stands out into the margin.`, `Die Zeile ist ${Math.round(Number(size) * 0.3515)} mm zu breit und ragt in den Rand.`]],
  [/Font shape [`'](.*?)' (?:undefined|in size .* not available)/, () => ['This look of the font does not exist, a similar one is used.', 'Diesen Schnitt der Schrift gibt es nicht, ein ähnlicher wird genommen.']],
  [/[`']h' float specifier changed to [`']ht'/, () => ['The picture or table did not fit here and may stand at the top of a page.', 'Das Bild oder die Tabelle passte hier nicht und kann oben auf einer Seite stehen.']],
]

const QUIET = /inputenc package ignored|Shell escape|csquotes' missing|destination with the same identifier|There were undefined|Label\(s\) may have changed|Please \(re\)run|There were multiply-defined|Token not allowed in a PDF string|Some font shapes were not available|rerun/i

export const isQuiet = ({ level, message }: Trouble): boolean => level !== 'error' && QUIET.test(message)

export function plainly({ message, near }: Trouble): Words | null {
  for (const [rule, say] of RULES) {
    const found = rule.exec(message)
    if (found) return say(found, near)
  }
  return null
}
