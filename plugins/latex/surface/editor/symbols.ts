import type { Words } from '../core/words.ts'

export type Symbol = { sign: string; command: string; needs: string }
export type Group = { name: Words; symbols: Symbol[] }

const group = (en: string, de: string, list: string): Group => ({
  name: [en, de],
  symbols: list.trim().split(/\s+/).map((one) => {
    const [sign = '', command = '', needs = ''] = one.split('_')
    return { sign, command: `\\${command}`, needs: needs === '' ? '' : needs === 'm' ? 'amsmath' : 'amssymb' }
  }),
})

export const GROUPS: readonly Group[] = [
  group('Greek letters', 'Griechische Buchstaben', `
    α_alpha β_beta γ_gamma δ_delta ϵ_epsilon ε_varepsilon ζ_zeta η_eta θ_theta ϑ_vartheta ι_iota κ_kappa λ_lambda μ_mu ν_nu ξ_xi π_pi ϖ_varpi ρ_rho ϱ_varrho σ_sigma ς_varsigma τ_tau υ_upsilon ϕ_phi φ_varphi χ_chi ψ_psi ω_omega
    Γ_Gamma Δ_Delta Θ_Theta Λ_Lambda Ξ_Xi Π_Pi Σ_Sigma Υ_Upsilon Φ_Phi Ψ_Psi Ω_Omega`),
  group('Calculating', 'Rechnen', `
    ±_pm ∓_mp ×_times ÷_div ⋅_cdot ∗_ast ⋆_star ∘_circ •_bullet ⊕_oplus ⊖_ominus ⊗_otimes ⊙_odot ∑_sum ∏_prod ∐_coprod ∫_int ∬_iint_m ∭_iiint_m ∮_oint √_sqrt{} ∂_partial ∇_nabla ∞_infty`),
  group('Comparing', 'Vergleichen', `
    ≤_leq ≥_geq ≠_neq ≈_approx ≡_equiv ∼_sim ≃_simeq ≅_cong ∝_propto ≪_ll ≫_gg ≺_prec ≻_succ ⪯_preceq ⪰_succeq ⩽_leqslant_s ⩾_geqslant_s ≲_lesssim_s ≳_gtrsim_s ∥_parallel ⊥_perp ∣_mid ∤_nmid_s`),
  group('Sets and logic', 'Mengen und Logik', `
    ∈_in ∉_notin ∋_ni ⊂_subset ⊆_subseteq ⊊_subsetneq_s ⊃_supset ⊇_supseteq ∪_cup ∩_cap ⋃_bigcup ⋂_bigcap ∖_setminus ∅_emptyset ∅_varnothing_s ∀_forall ∃_exists ∄_nexists_s ¬_neg ∧_wedge ∨_vee ⊢_vdash ⊨_models ∴_therefore_s ∵_because_s ℕ_mathbb{N}_s ℤ_mathbb{Z}_s ℚ_mathbb{Q}_s ℝ_mathbb{R}_s ℂ_mathbb{C}_s`),
  group('Arrows', 'Pfeile', `
    →_to ←_leftarrow ↔_leftrightarrow ⇒_Rightarrow ⇐_Leftarrow ⇔_Leftrightarrow ⟹_implies_m ⟺_iff ↦_mapsto ⟶_longrightarrow ⟼_longmapsto ↑_uparrow ↓_downarrow ↕_updownarrow ↗_nearrow ↘_searrow ↙_swarrow ↖_nwarrow ↪_hookrightarrow ↩_hookleftarrow ⇀_rightharpoonup ⇌_rightleftharpoons ⇝_rightsquigarrow_s`),
  group('More', 'Weiteres', `
    …_ldots ⋯_cdots ⋮_vdots ⋱_ddots ⟨_langle ⟩_rangle ⌊_lfloor ⌋_rfloor ⌈_lceil ⌉_rceil ‖_| ′_prime †_dagger ‡_ddagger ∠_angle △_triangle □_square_s ◊_lozenge_s ♠_spadesuit ♣_clubsuit ♡_heartsuit ♢_diamondsuit ℓ_ell ℏ_hbar ℜ_Re ℑ_Im ℵ_aleph ℘_wp ♭_flat ♮_natural ♯_sharp`),
]

export function sought(words: string): Group[] {
  const wanted = words.trim().toLowerCase().replace(/^\\/, '')
  if (wanted === '') return [...GROUPS]
  const isIt = ({ sign, command }: Symbol, names: Words) => sign === words.trim() || command.toLowerCase().includes(wanted) || names.some((name) => name.toLowerCase().includes(wanted))
  return GROUPS.map(({ name, symbols }) => ({ name, symbols: symbols.filter((one) => isIt(one, name)) })).filter(({ symbols }) => symbols.length > 0)
}
