export type PackageCategory = 'math' | 'layout' | 'tables' | 'graphics' | 'citations' | 'code'

export type TexPackageSpec = {
  id: string
  name: string
  category: PackageCategory
  description: string
  options?: string
  bundled: boolean
  filePath?: string
  source?: string
}

export const PACKAGE_CATALOG: TexPackageSpec[] = [
  { id: 'amsmath', name: 'amsmath', category: 'math', description: 'AMS mathematical environments (align, gather, cases, matrices).', bundled: true },
  { id: 'amssymb', name: 'amssymb', category: 'math', description: 'Extended math symbols (\\mathbb, \\mathcal, relations, arrows).', bundled: true },
  { id: 'amsthm', name: 'amsthm', category: 'math', description: 'Theorem, lemma, definition, and proof environments.', bundled: true },
  { id: 'booktabs', name: 'booktabs', category: 'tables', description: 'Publication-quality table rules (\\toprule, \\midrule, \\bottomrule).', bundled: true },
  { id: 'longtable', name: 'longtable', category: 'tables', description: 'Multi-page tables with repeating headers and footers.', bundled: true },
  { id: 'geometry', name: 'geometry', category: 'layout', description: 'Flexible page dimensions and margins.', options: 'margin=1in', bundled: true },
  { id: 'fancyhdr', name: 'fancyhdr', category: 'layout', description: 'Custom page headers and footers for reports and theses.', bundled: true },
  { id: 'microtype', name: 'microtype', category: 'layout', description: 'Subtle typographic protrusion and kerning refinements.', bundled: true },
  { id: 'balance', name: 'balance', category: 'layout', description: 'Balance two-column pages on the final page of journals.', bundled: true },
  { id: 'hyperref', name: 'hyperref', category: 'citations', description: 'Clickable internal cross-references, bookmarks, and URLs.', bundled: true },
  { id: 'natbib', name: 'natbib', category: 'citations', description: 'Flexible author-year and numeric citations (\\citet, \\citep).', bundled: true },
  { id: 'url', name: 'url', category: 'citations', description: 'Line-breaking formatting for URLs and file paths.', bundled: true },
  { id: 'graphicx', name: 'graphicx', category: 'graphics', description: 'Enhanced image inclusion and scaling (\\includegraphics).', bundled: true },
  { id: 'xcolor', name: 'xcolor', category: 'graphics', description: 'Driver-independent color extensions (\\textcolor, \\colorbox).', bundled: true },
  { id: 'tikz', name: 'tikz', category: 'graphics', description: 'Vector graphics, plots, and scientific diagrams in LaTeX.', bundled: true },
  { id: 'caption', name: 'caption', category: 'tables', description: 'Customize figure and table caption styles and spacing.', bundled: true },
  { id: 'float', name: 'float', category: 'layout', description: 'Improved float placement including [H] exact positioning.', bundled: true },
  { id: 'babel', name: 'babel', category: 'layout', description: 'Multilingual hyphenation and localized headings.', options: 'english', bundled: true },
  {
    id: 'siunitx',
    name: 'siunitx',
    category: 'math',
    description: 'Consistent SI units and scientific numbers (\\SI, \\num, \\unit).',
    bundled: false,
    filePath: 'packages/siunitx.sty',
    source: `\\NeedsTeXFormat{LaTeX2e}
\\ProvidesPackage{siunitx}[2026/01/01 Lightweight SI units support]
\\newcommand{\\num}[1]{\\ensuremath{#1}}
\\newcommand{\\unit}[1]{\\ensuremath{\\mathrm{#1}}}
\\newcommand{\\si}[1]{\\unit{#1}}
\\newcommand{\\qty}[2]{\\ensuremath{#1\\,\\mathrm{#2}}}
\\newcommand{\\SI}[2]{\\qty{#1}{#2}}
\\endinput
`,
  },
  {
    id: 'listings',
    name: 'listings',
    category: 'code',
    description: 'Clean monospace source code blocks (\\begin{lstlisting}, \\lstinline).',
    bundled: false,
    filePath: 'packages/listings.sty',
    source: `\\NeedsTeXFormat{LaTeX2e}
\\ProvidesPackage{listings}[2026/01/01 Lightweight code listings]
\\RequirePackage{verbatim}
\\newcommand{\\lstset}[1]{}
\\newcommand{\\lstinline}[2][]{{\\ttfamily\\small #2}}
\\newenvironment{lstlisting}[1][]{\\par\\medskip\\begingroup\\small\\ttfamily\\verbatim}{\\endverbatim\\endgroup\\medskip\\par}
\\endinput
`,
  },
  {
    id: 'algorithm2e',
    name: 'algorithm2e',
    category: 'code',
    description: 'Clean pseudocode blocks (algorithm, \\KwIn, \\KwOut, \\If, \\For, \\Return).',
    bundled: false,
    filePath: 'packages/algorithm2e.sty',
    source: `\\NeedsTeXFormat{LaTeX2e}
\\ProvidesPackage{algorithm2e}[2026/01/01 Lightweight algorithm pseudocode]
\\newcounter{algorithm}
\\newenvironment{algorithm}[1][htbp]{%
  \\refstepcounter{algorithm}%
  \\par\\medskip\\noindent\\hrulefill\\par\\noindent\\textbf{Algorithm \\thealgorithm.}\\ %
  \\begin{list}{}{\\leftmargin=1.4em\\itemsep=2pt\\parsep=0pt}\\item[]%
}{%
  \\end{list}\\noindent\\hrulefill\\par\\medskip%
}
\\newcommand{\\KwIn}[1]{\\par\\noindent\\textbf{Input:} #1\\par}
\\newcommand{\\KwOut}[1]{\\par\\noindent\\textbf{Output:} #1\\par}
\\newcommand{\\KwData}[1]{\\par\\noindent\\textbf{Data:} #1\\par}
\\newcommand{\\KwResult}[1]{\\par\\noindent\\textbf{Result:} #1\\par}
\\newcommand{\\If}[2]{\\par\\noindent\\textbf{if} #1 \\textbf{then} #2 \\textbf{end}\\par}
\\newcommand{\\For}[2]{\\par\\noindent\\textbf{for} #1 \\textbf{do} #2 \\textbf{end}\\par}
\\newcommand{\\While}[2]{\\par\\noindent\\textbf{while} #1 \\textbf{do} #2 \\textbf{end}\\par}
\\newcommand{\\Return}[1]{\\textbf{return} #1}
\\endinput
`,
  },
  {
    id: 'cleveref',
    name: 'cleveref',
    category: 'citations',
    description: 'Automatic reference prefixes (\\cref, \\Cref).',
    bundled: false,
    filePath: 'packages/cleveref.sty',
    source: `\\NeedsTeXFormat{LaTeX2e}
\\ProvidesPackage{cleveref}[2026/01/01 Lightweight smart cross-references]
\\newcommand{\\cref}[1]{Ref.~\\ref{#1}}
\\newcommand{\\Cref}[1]{Reference~\\ref{#1}}
\\newcommand{\\crefname}[3]{}
\\endinput
`,
  },
  {
    id: 'todonotes',
    name: 'todonotes',
    category: 'layout',
    description: 'Inline review notes and highlighted TODO callouts (\\todo).',
    bundled: false,
    filePath: 'packages/todonotes.sty',
    source: `\\NeedsTeXFormat{LaTeX2e}
\\ProvidesPackage{todonotes}[2026/01/01 Lightweight inline TODO callouts]
\\RequirePackage{xcolor}
\\newcommand{\\todo}[2][]{\\colorbox{yellow!35}{\\scriptsize\\sffamily\\textbf{TODO:} #2}}
\\newcommand{\\missingfigure}[2][]{\\par\\medskip\\fbox{\\parbox{0.9\\linewidth}{\\centering\\sffamily\\small Missing figure: #2}}\\medskip\\par}
\\endinput
`,
  },
  {
    id: 'framed',
    name: 'framed',
    category: 'layout',
    description: 'Boxed and shaded callout environments (\\begin{framed}, \\begin{shaded}).',
    bundled: false,
    filePath: 'packages/framed.sty',
    source: `\\NeedsTeXFormat{LaTeX2e}
\\ProvidesPackage{framed}[2026/01/01 Lightweight framed callout boxes]
\\RequirePackage{xcolor}
\\newenvironment{framed}{\\par\\medskip\\noindent\\begin{lrbox}{\\@tempboxa}\\begin{minipage}{0.96\\linewidth}}{\\end{minipage}\\end{lrbox}\\fbox{\\usebox{\\@tempboxa}}\\par\\medskip}
\\newenvironment{shaded}{\\par\\medskip\\noindent\\begin{lrbox}{\\@tempboxa}\\begin{minipage}{0.96\\linewidth}}{\\end{minipage}\\end{lrbox}\\colorbox{black!5}{\\usebox{\\@tempboxa}}\\par\\medskip}
\\endinput
`,
  },
  {
    id: 'subcaption',
    name: 'subcaption',
    category: 'graphics',
    description: 'Side-by-side subfigures and subtables (\\begin{subfigure}).',
    bundled: false,
    filePath: 'packages/subcaption.sty',
    source: `\\NeedsTeXFormat{LaTeX2e}
\\ProvidesPackage{subcaption}[2026/01/01 Lightweight subfigure environment]
\\newenvironment{subfigure}[2][b]{\\begin{minipage}[#1]{#2}\\centering}{\\end{minipage}}
\\newenvironment{subtable}[2][b]{\\begin{minipage}[#1]{#2}\\centering}{\\end{minipage}}
\\endinput
`,
  },
  {
    id: 'lipsum',
    name: 'lipsum',
    category: 'layout',
    description: 'Placeholder dummy text generator (\\lipsum).',
    bundled: false,
    filePath: 'packages/lipsum.sty',
    source: `\\NeedsTeXFormat{LaTeX2e}
\\ProvidesPackage{lipsum}[2026/01/01 Lightweight placeholder paragraphs]
\\newcommand{\\lipsum}[1][1]{Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.\\par}
\\endinput
`,
  },
]

export function detectUsedPackages(mainSource: string): Set<string> {
  const used = new Set<string>()
  for (const match of mainSource.matchAll(/\\usepackage(?:\[[^\]]*\])?\{([^{}]+)\}/g)) {
    for (const pkg of match[1].split(',')) {
      const name = pkg.trim()
      if (name) used.add(name)
    }
  }
  return used
}

export function addUsePackage(mainSource: string, name: string, options?: string): string {
  const used = detectUsedPackages(mainSource)
  if (used.has(name)) return mainSource
  const line = options ? `\\usepackage[${options}]{${name}}\n` : `\\usepackage{${name}}\n`
  const matches = [...mainSource.matchAll(/\\usepackage(?:\[[^\]]*\])?\{[^{}]+\}\n?/g)]
  if (matches.length > 0) {
    const last = matches[matches.length - 1]
    const idx = (last.index ?? 0) + last[0].length
    const prefix = mainSource.slice(0, idx)
    const sep = prefix.endsWith('\n') ? '' : '\n'
    return prefix + sep + line + mainSource.slice(idx)
  }
  const docClass = mainSource.match(/\\documentclass(?:\[[^\]]*\])?\{[^{}]+\}\n?/)
  if (docClass && docClass.index !== undefined) {
    const idx = docClass.index + docClass[0].length
    const prefix = mainSource.slice(0, idx)
    const sep = prefix.endsWith('\n') ? '' : '\n'
    return prefix + sep + line + mainSource.slice(idx)
  }
  return line + mainSource
}

export function removeUsePackage(mainSource: string, name: string): string {
  const escaped = name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  return mainSource.replace(new RegExp(`\\\\usepackage(?:\\[[^\\]]*\\])?\\{\\s*${escaped}\\s*\\}\\n?`, 'g'), '')
}
