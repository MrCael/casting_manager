# Casting Manager Roadmap

Each **stage** centers on one part of the project. Each **sub-stage** is one commit that leaves `main` building, passing CI and deploying.

**Rules for every constraint commit (Stages 4–7).** One commit holds all of these:

1. Fields in the Rust problem model, the Zod schema and the generated TS types.
2. The CNF encoding.
3. A check in the hard-constraint verifier (hard rules) or a cost term in the cost calculator (soft rules).
4. The form in the UI where the director enters the rule.
5. Unit tests, plus the rule added to the proptest generator.

## Stage 0: Repo foundation

- [x] 0.1 pnpm workspace root: `pnpm-workspace.yaml`, `.gitignore`, `.editorconfig`, Prettier, README stub
- [x] 0.2 `solver/` Rust crate skeleton with rustfmt/clippy config and one passing test
- [x] 0.3 `web/` Vite + React 19 + strict TypeScript app with ESLint
- [x] 0.4 Tailwind + shadcn/ui set up in `web/`, with a placeholder layout shell
- [x] 0.5 `shared/` package with Zod and Vitest, used by `web/`
- [x] 0.6 GitHub Actions CI: lint and test for Rust and TS on push and PR
- [x] 0.7 `wasm-pack` build of `solver/`; `web/` imports it with `vite-plugin-wasm` and calls a dummy function; CI builds the WASM
- [x] 0.8 GitHub Pages deploy on merge to `main` (`base` path set in `vite.config.ts`)

## Stage 1: Thin end-to-end slice

Goal: a deployed page where Solve returns one casting and one running order for a hard-coded sample show.

- [x] 1.1 CNF builder: variable allocator, clause type, literal helpers
- [x] 1.2 `Solver` trait and batsat backend; solve toy CNFs (SAT and UNSAT)
- [x] 1.3 Cardinality encodings (sequential counter); proptest against a direct cardinality oracle plus exhaustive truth-table checks for small inputs
- [x] 1.4 Minimal problem model (dancers, dances, slots) in Rust with serde, a Zod mirror in `shared/`, and type generation with ts-rs/tsify
- [x] 1.5 Casting variables `x[dancer][dance]` + **H9** cast size (single cast)
- [x] 1.6 Order variables `pos[piece][slot]` as a permutation; every piece placed once (**H3**, all pieces required for now)
- [x] 1.7 Decode a model into a `Result` (casting + order); hard-constraint verifier used in tests
- [x] 1.8 WASM entry point `solve(problem) -> result`
- [x] 1.9 Web Worker + Comlink wrapper around the WASM module
- [x] 1.10 Zustand store with a sample project; Solve button; result shown as a lineup and casting table
- [x] 1.11 Playwright smoke test (load sample → solve → see result), run in CI

## Stage 2: Project data and persistence

- [ ] 2.1 Full input schema from the "Inputs" section of `constraints.md` (pieces, dances, dancers, show), in Zod and Rust
- [ ] 2.2 Dancers table: add, edit, delete, min/max dances
- [ ] 2.3 Pieces editor: dances, band numbers and intermissions; length, required/optional + priority (not for intermissions); for dances, energy, style, cast size and alternates (exact or range), makeup (anyone, partner, all men, all women), cast setting (single, double, double if needed), roles, late/early time
- [ ] 2.4 Show settings form: name, min/max runtime, minimum change time, default dances per dancer (intermissions are added in the pieces editor)
- [ ] 2.5 Dancer × dance grid: skill fit and want/neutral/avoid
- [ ] 2.6 Dexie database: autosave, project list, open and delete projects
    - Persist or otherwise scope ID generation so IDs remain unique when projects are reopened across app sessions.
    - Store a format version number with each project, so older projects can be converted when the schema changes.
- [ ] 2.7 JSON export and import of a whole project, validated with Zod
    - Include the format version number from 2.6 in exported files and check it on import.
- [ ] 2.8 CSV roster import, with a preview and error report

## Stage 3: Rule framework and MaxSAT

- [ ] 3.1 Rule schema: id, enabled, hard/soft, weight, parameters (Zod + Rust); disabled rules are skipped by the encoder
- [ ] 3.2 Soft clauses: relaxation variables with weights; any rule can be encoded as hard or soft; rewards encoded as costs for missing them
- [ ] 3.3 Weighted totalizer encoding: outputs for the summed weight of broken soft rules, built once so its upper bound can be tightened without re-encoding; proptest against a direct weighted-sum oracle plus exhaustive truth-table checks for small inputs
- [ ] 3.4 Weighted MaxSAT loop: bound the total cost with the totalizer and tighten until UNSAT; tested against brute force on tiny problems
- [ ] 3.5 Stream each better result from the worker, with cancellation and a time limit
- [ ] 3.6 Rules editor UI: list of rules, on/off, hard/soft, weight
- [ ] 3.7 Cost breakdown per rule returned with each result and shown in the UI

## Stage 4: Casting constraints

- [ ] 4.1 **H10** required casting and **H11** forbidden casting
- [ ] 4.2 **H12** per-dancer load: a global default with per-dancer overrides
- [ ] 4.3 **H13** together / apart
- [ ] 4.4 **H14** named roles
- [ ] 4.5 **H15** alternates (min/max, not in the main cast)
- [ ] 4.6 **H16** double casts: A/B casting variables, **H9** counted per cast (change-time check comes in 6.4)
    - Double-cast dances have no alternates, because the A and B casts cover for each other. A "double if needed" dance uses its alternates only if it stays single-cast.
    - A dancer in both casts can't cover for themselves. Decide whether to limit the overlap between casts or charge a cost for it.
- [ ] 4.7 **H17** gendered dances
- [ ] 4.8 **H18** partner dance: equal numbers of men and women in each cast and among the alternates
- [ ] 4.9 **S1** skill fit (alternates at a lower weight)
- [ ] 4.10 **S2** want/avoid preferences
- [ ] 4.11 **S3** fairness (spread in dances per dancer)
- [ ] 4.12 **S4** alternate fairness
- [ ] 4.13 **S10** prefer a single cast

## Stage 5: Show-order constraints

- [ ] 5.1 Optional pieces and band numbers: inclusion variables, a variable slot count, **H3** for required pieces only, **S5** and **S6**
- [ ] 5.2 **H8** intermissions: split the show into acts; the solver places intermissions unless pinned
- [ ] 5.3 **H1** runtime: a pseudo-Boolean sum of piece and intermission lengths between min and max
- [ ] 5.4 **H4** pins (opener, closer, before or after an intermission, slot N)
- [ ] 5.5 **H5** immediately follows
- [ ] 5.6 **H6** not adjacent
- [ ] 5.7 **H7** clusters
- [ ] 5.8 **S16** act balance

## Stage 6: Change time (links casting and order)

- [ ] 6.1 **H2** change time for single-cast shows with the global minimum; the gap is the minutes of the pieces in between
- [ ] 6.2 **H2** overrides per dance and per dancer; an intermission resets the clock
- [ ] 6.3 **S9** late entrance / early exit adds the dance's minutes to the gap, at a cost per use
- [ ] 6.4 **H16** + **H2**: check change time on both the A-night and the B-night lineup
- [ ] 6.5 **S7** change-time buffer
- [ ] 6.6 **S8** alternate change time
    - Extend **S8** to double-cast dances: a dancer covering for the other cast should also meet the change time.

## Stage 7: Energy and style

- [ ] 7.1 **S11** energy runs
- [ ] 7.2 **S12** energy jumps
- [ ] 7.3 **S13** energy bookends
- [ ] 7.4 **S14** energy curve, with an editor for the target curve
- [ ] 7.5 **S15** style variety

## Stage 8: Results and hand editing

- [ ] 8.1 Top-K distinct results with blocking clauses
- [ ] 8.2 Ranked results list: total cost and per-rule breakdown, side-by-side comparison
- [ ] 8.3 Result detail view: lineup timeline and casting grid
- [ ] 8.4 Verifier exposed through WASM; any edited result is checked live and broken rules are highlighted
- [ ] 8.5 dnd-kit: drag to reorder pieces in the lineup
- [ ] 8.6 dnd-kit: drag dancers between dances, alternates and roles
- [ ] 8.7 Accept a result: save it to the project as the current lineup
- [ ] 8.8 **S17** keep the previous solution when re-solving
- [ ] 8.9 Export the accepted lineup (JSON, CSV and a printable view)

## Stage 9: Hardening and release

- [ ] 9.1 Infeasibility report: when no solution exists, find a small set of conflicting rules (assumption-based UNSAT core) and show it
- [ ] 9.2 Full-model proptest: every returned result passes the verifier for every hard rule
- [ ] 9.3 Benchmark shows and criterion benchmarks, run in CI
- [ ] 9.4 Encoding speedups from the benchmarks (e.g. symmetry breaking, better cardinality encodings)
- [ ] 9.5 Playwright end-to-end tests of the full flow (build a show → solve → edit → accept → export)
- [ ] 9.6 Accessibility and empty, loading and error states
- [ ] 9.7 README with screenshots, an architecture overview and a link to the live demo

## Stage 10 (optional): Hand-built CDCL solver

- [ ] 10.1 Second `Solver` implementation: unit propagation with watched literals
- [ ] 10.2 Conflict analysis (1-UIP) and clause learning
- [ ] 10.3 VSIDS branching and restarts
- [ ] 10.4 Backend selectable in settings; differential tests and benchmarks against batsat

## Stage 11 (optional): LNS fallback

- [ ] 11.1 Large-neighborhood search: fix most of the best result and re-solve a neighborhood
- [ ] 11.2 Switch to LNS automatically when exact solving runs out of time; show which method produced each result

## Stage 12 (optional): Festival mode

- [ ] 12.1 Model a festival: many dances cast up front, performances defined later
- [ ] 12.2 Casting solve with no fixed schedule (change time ignored, other casting rules kept)
- [ ] 12.3 Per-performance subset solve: pick pieces from the cast pool and order them for each short show
- [ ] 12.4 Shared casting across shows: one project holds several shows that share dancers, pieces and casting; each show has its own settings, pieces and running order, and the casting must meet the change time in every show
    - Convert older projects by turning their one show into a list of one that uses every piece.
    - Decide whether a piece can be required in one show and optional in another, and whether dancer limits apply per show or in total.
