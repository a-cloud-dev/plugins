const SPLIT = /\s+/

const words = (list: string): string[] => list.trim().split(SPLIT)

export const PLAIN = words(`
  alpha beta gamma delta epsilon varepsilon zeta eta theta vartheta iota kappa lambda mu nu xi pi rho sigma tau upsilon phi varphi chi psi omega
  Gamma Delta Theta Lambda Xi Pi Sigma Upsilon Phi Psi Omega
  le ge leq geq neq approx equiv sim simeq cong propto ll gg subset subseteq supset supseteq in notin ni cup cap setminus emptyset varnothing
  times cdot div pm mp ast star circ bullet oplus otimes wedge vee neg forall exists nexists nabla partial infty hbar ell Re Im aleph
  to rightarrow leftarrow Rightarrow Leftarrow leftrightarrow Leftrightarrow mapsto longrightarrow implies iff uparrow downarrow
  sum prod int iint iiint oint bigcup bigcap lim sup inf max min sin cos tan cot sec csc arcsin arccos arctan sinh cosh tanh log ln exp det dim ker gcd arg deg Pr
  ldots cdots vdots ddots dots quad qquad left right big Big bigg Bigg langle rangle lfloor rfloor lceil rceil lvert rvert lVert rVert
  maketitle tableofcontents listoffigures listoftables newpage clearpage cleardoublepage pagebreak linebreak noindent centering raggedright raggedleft
  tiny scriptsize footnotesize small normalsize large Large LARGE huge Huge bfseries itshape ttfamily sffamily scshape upshape mdseries
  item hline toprule midrule bottomrule today appendix printbibliography printindex frontmatter mainmatter backmatter pause titlepage
  textwidth linewidth columnwidth textheight paperwidth paperheight baselineskip parindent parskip protect relax par bigskip medskip smallskip hfill vfill
  LaTeX TeX textbackslash textasciitilde textasciicircum textendash textemdash textellipsis nonumber notag limits nolimits displaystyle textstyle
`)

export const TAKING = words(`
  part:1 chapter:1 section:1 subsection:1 subsubsection:1 paragraph:1 subparagraph:1 title:1 author:1 date:1 subtitle:1 institute:1 frametitle:1 framesubtitle:1
  textbf:1 textit:1 emph:1 underline:1 texttt:1 textsf:1 textsc:1 textrm:1 textsuperscript:1 textsubscript:1 textcolor:2 color:1 colorbox:2 footnote:1 footnotemark:0 enquote:1 mbox:1 fbox:1 parbox:2 makebox:1
  frac:2 dfrac:2 tfrac:2 binom:2 sqrt:1 hat:1 bar:1 vec:1 dot:1 ddot:1 tilde:1 overline:1 widehat:1 widetilde:1 overbrace:1 underbrace:1 overset:2 underset:2 stackrel:2 text:1 mathbf:1 mathrm:1 mathbb:1 mathcal:1 mathfrak:1 mathsf:1 mathit:1 boldsymbol:1 bm:1 operatorname:1 substack:1 xrightarrow:1
  label:1 ref:1 eqref:1 pageref:1 autoref:1 nameref:1 cref:1 Cref:1 vref:1 hyperref:1 href:2 url:1 caption:1 includegraphics:1 graphicspath:1 input:1 include:1 includeonly:1 includepdf:1 subfile:1
  cite:1 citep:1 citet:1 citeauthor:1 citeyear:1 parencite:1 textcite:1 autocite:1 footcite:1 fullcite:1 nocite:1 addbibresource:1 bibliography:1 bibliographystyle:1
  usepackage:1 documentclass:1 newcommand:2 renewcommand:2 newenvironment:3 newtheorem:2 DeclareMathOperator:2 setlength:2 addtolength:2 setcounter:2 addtocounter:2 stepcounter:1 vspace:1 hspace:1 rule:2 pagestyle:1 thispagestyle:1 pagenumbering:1 addcontentsline:3
  multicolumn:3 multirow:3 cline:1 cmidrule:1 rowcolor:1 cellcolor:1 subcaption:1 subcaptionbox:2 raisebox:2 resizebox:3 scalebox:2 rotatebox:2 centerline:1
  usetheme:1 usecolortheme:1 usetikzlibrary:1 tikzset:1 pgfplotsset:1 hypersetup:1 geometry:1 lstset:1 lstinputlisting:1 selectlanguage:1 foreignlanguage:2 qty:2 unit:1 num:1 SI:2 si:1 gls:1 glspl:1 Gls:1 newglossaryentry:2 newacronym:3 index:1 todo:1 only:1 visible:1 uncover:1 alert:1
`).map((one): readonly [string, number] => {
  const [name = '', count = '1'] = one.split(':')
  return [name, Number(count)]
})

export const ENVIRONMENTS = words(`
  document abstract itemize enumerate description quote quotation verse center flushleft flushright verbatim minipage titlepage
  figure figure* table table* tabular tabular* tabularx tabularray longtable tblr wrapfigure subfigure subtable
  equation equation* align align* aligned gather gather* gathered multline multline* split cases array matrix pmatrix bmatrix vmatrix Bmatrix subequations math displaymath
  theorem lemma proof definition corollary proposition example remark
  frame block alertblock exampleblock columns column tikzpicture axis scope lstlisting minted algorithm algorithmic thebibliography appendices multicols letter
`)

export const PACKAGES = words(`
  amsmath amssymb amsthm mathtools babel fontenc inputenc lmodern microtype graphicx xcolor hyperref cleveref booktabs tabularx longtable array multirow caption subcaption float wrapfig
  biblatex natbib csquotes geometry fancyhdr setspace parskip titlesec tocloft enumitem listings algorithm algpseudocode algorithm2e siunitx tikz pgfplots tikz-cd circuitikz
  fontspec unicode-math polyglossia newtxtext newtxmath tgpagella tgtermes libertinus url footmisc appendix pdfpages glossaries makeidx todonotes xspace xparse bm dsfont mathrsfs
  tcolorbox mdframed framed multicol lipsum blindtext tabularray lineno scrlayer-scrpage cancel physics mhchem chemfig forest nicematrix ifthen etoolbox acro soul ulem
`)

export const CLASSES = words('article report book letter beamer scrartcl scrreprt scrbook scrlttr2 memoir standalone minimal IEEEtran acmart revtex4-2 moderncv exam')

const LISTS = /^(itemize|enumerate|description)$/

export const inside = (name: string): string => {
  if (LISTS.test(name)) return '\\item ${}'
  if (/^figure\*?$/.test(name)) return '\\centering\n\t\\includegraphics[width=0.8\\linewidth]{${picture}}\n\t\\caption{${caption}}\n\t\\label{fig:${label}}'
  if (/^table\*?$/.test(name)) return '\\centering\n\t\\begin{tabular}{${ll}}\n\t\t${}\n\t\\end{tabular}\n\t\\caption{${caption}}\n\t\\label{tab:${label}}'
  return '${}'
}
