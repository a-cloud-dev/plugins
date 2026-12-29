const PATHS: Record<string, string> = {
  TEXINPUTS: 'tex',
  TFMFONTS: 'tfm',
  VFFONTS: 'vf',
  T1FONTS: 'type1',
  ENCFONTS: 'enc',
  TEXFONTMAPS: 'map',
  OPENTYPEFONTS: 'opentype',
  TTFONTS: 'truetype',
  CMAPFONTS: 'cmap',
  MISCFONTS: 'misc',
  SFDFONTS: 'sfd',
  BSTINPUTS: 'bst',
  BIBINPUTS: 'bib',
  BIBTEX_CSFINPUTS: 'csf',
  INDEXSTYLE: 'ist',
  DVIPDFMXINPUTS: 'dvipdfmx',
  TEXFORMATS: 'fmt',
  WEB2C: 'cnf',
  TEXPOOL: 'cnf',
}

const LIMITS = `shell_escape = f
openout_any = p
openin_any = a
parse_first_line = t
main_memory = 5000000
extra_mem_top = 0
font_mem_size = 8000000
font_max = 9000
hash_extra = 600000
pool_size = 6250000
string_vacancies = 90000
max_strings = 500000
pool_free = 47500
buf_size = 200000
trie_size = 1100000
hyph_size = 8191
nest_size = 1000
max_in_open = 15
param_size = 20000
save_size = 200000
stack_size = 10000
ocp_buf_size = 500000
ocp_stack_size = 10000
ocp_list_size = 1000
error_line = 254
half_error_line = 127
max_print_line = 10000
ent_str_size = 250
glob_str_size = 250000
max_ent_ints = 3000
max_ent_strs = 3000
MAKETEXTFM = 0
MAKETEXMF = 0
MAKETEXPK = 0
MKTEXTFM = 0
MKTEXPK = 0
`

export function settingsOf(root: string, room: number, also: string): string {
  const paths = Object.entries(PATHS).map(([name, kind]) => `${name} = .${also}:${root}/${kind}`)
  return `${paths.join('\n')}\n${LIMITS}extra_mem_bot = ${room}\n`
}
