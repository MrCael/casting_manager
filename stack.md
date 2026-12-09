# Casting Manager: Tech Stack

A static web app that helps a dance director cast dancers and order a show. The director enters constraints. A SAT-based solver running in the browser returns ranked lineups and castings, which the director can review and edit by hand.

**Hosting limit:** the app is deployed to **GitHub Pages**, which serves static files only. There is no backend, so all computation, solving included, runs in the user's browser, and all data is stored there.

---

## Architecture at a Glance

```
┌──────────────────────────── Browser ─────────────────────────────┐
│                                                                  │
│  React UI (TypeScript)                                           │
│   ├─ Forms / tables (shadcn/ui + Tailwind)                       │
│   ├─ Drag-and-drop result editing (dnd-kit)                      │
│   └─ App state (Zustand) ──validated by── Zod schemas            │
│            │                                   ▲                 │
│            │ save / load                       │                 │
│            ▼                                   │                 │
│   IndexedDB (Dexie)  ◄── JSON / CSV import & export              │
│            │                                                     │
│            │ problem JSON (Comlink call)       │ ranked results  │
│            ▼                                   │ (streamed)      │
│  ┌──────────────── Web Worker ─────────────────┴──────┐          │
│  │  Rust solver compiled to WebAssembly               │          │
│  │   1. Encode constraints → CNF (+ cardinality enc.) │          │
│  │   2. CDCL SAT backend (batsat / splr)              │          │
│  │   3. Weighted MaxSAT loop → top-K distinct results │          │
│  └────────────────────────────────────────────────────┘          │
└──────────────────────────────────────────────────────────────────┘
        ▲
        │ static files (HTML, JS, .wasm)
GitHub Pages  ◄── GitHub Actions (build, lint, test, deploy on push to main)
```

---

## The Layers

### 1. Language and framework: TypeScript + React 19 + Vite

- **TypeScript (strict mode)** for all frontend code. The constraint model has many shapes (dances, dancers, groupings, ordering rules), and the compiler catches mismatches.
- **React 19** for the UI.
- **Vite** for the dev server and production build. It outputs plain static files that deploy straight to GitHub Pages.
    - `vite-plugin-wasm` (and `vite-plugin-top-level-await` if needed) lets the app import the Rust-generated `.wasm` package like a normal module.
    - Vite's built-in Web Worker support (`new Worker(new URL(...), { type: 'module' })`) bundles the solver worker.
    - Set `base` in `vite.config.ts` to the repo name so asset paths work on Pages.

### 2. UI: Tailwind CSS + shadcn/ui + dnd-kit

- **Tailwind CSS** for styling.
- **shadcn/ui** (built on Radix primitives) for accessible tables, dialogs, forms, tabs and so on. Its components are copied into the repo, not installed as a dependency, so they can be edited freely.
- **dnd-kit** for drag-and-drop: reordering dances in a lineup and moving dancers between dances after a solve.

### 3. State and validation: Zustand + Zod

- **Zustand** holds app state: the current project, its constraints, solver results and the result selected for editing.
- **Zod** schemas define the shape of everything that crosses a boundary:
    - user input from forms
    - files imported as JSON or CSV
    - the problem sent to the solver and the results it returns
- TypeScript types are inferred from the Zod schemas (`z.infer`), so each shape is defined in one place.

### 4. Persistence: IndexedDB via Dexie

- **Dexie** wraps IndexedDB, the browser's built-in database, to save projects locally. No server and no cost.
- **JSON export/import** of a whole project, for backups or to share with another person or device.
- **CSV import** of the dancer roster, e.g. from a spreadsheet.

### 5. Solver: Rust → WebAssembly in a Web Worker

**Why this design:** solving is CPU-heavy. Rust compiled to WASM runs close to native speed in the browser. Running it in a Web Worker keeps the UI responsive during a long solve.

**Tooling**

- `wasm-pack` + `wasm-bindgen` compile the Rust crate into a WASM module with JS bindings.
- `serde` + `serde-wasm-bindgen` (or JSON strings) move data between JS and Rust.
- `tsify` or `ts-rs` generate TypeScript types from Rust structs, which are kept in step with the Zod schemas.
- **Comlink** wraps the Worker's `postMessage` so the UI can call the solver like an async function. The worker streams back "best result so far" updates and can be cancelled.

**Solving pipeline (inside the Rust crate)**

1. **Encode:** turn the director's constraints into **CNF** (a conjunction of clauses over Boolean variables). Example variables:
    - `x[dancer][dance]`: the dancer is cast in the dance
    - `pos[dance][slot]`: the dance is placed at that position in the show

    Count limits ("at most N dances per dancer", "at least K dancers in a dance") use **cardinality encodings** (sequential counter / totalizer).

2. **Solve:** pass the clauses to a **pure-Rust CDCL SAT solver** (`batsat` or `splr`). C/C++ solvers such as OR-Tools don't compile cleanly to WASM, so they aren't used.
3. **Optimize (weighted MaxSAT):**
    - **Hard constraints** must hold in every solution.
    - **Soft constraints** (preferences, nice-to-haves) each carry a weight, and a solution's cost is the total weight of the soft constraints it breaks.
    - Lower the cost repeatedly: each time a solution is found, add a totalizer constraint "cost < current cost" and solve again, until no cheaper solution exists.
4. **Top-K results:** after a solution is accepted, add a **blocking clause** that rules out that exact assignment, then solve again. This yields K distinct ranked results for the director to compare.

**Extension points**

- A `Solver` trait in Rust hides the backend, so implementations can be swapped:
    - **Hand-built CDCL solver** (watched literals, VSIDS, clause learning) as a stretch goal
    - **Large-neighborhood search (LNS)** heuristic as a fallback if exact solving is too slow for time-window constraints

---

## How a Solve Works, End to End

1. The director edits dancers, dances and constraints in the React UI. Zustand holds the state, and Dexie autosaves it.
2. The director clicks **Solve**. The UI validates the project with Zod and serializes it into a problem object.
3. Comlink sends the problem to the **Web Worker**, which loads the WASM solver.
4. The Rust solver encodes, solves and optimizes, streaming each improved result back to the UI.
5. The UI shows the ranked top-K results. The director picks one and adjusts it with drag-and-drop.
6. The edited lineup is saved to IndexedDB and can be exported as JSON.

---

## Repo Layout (pnpm workspaces monorepo)

```
casting_manager/
├─ solver/          # Rust crate → compiled to WASM (wasm-pack)
│  ├─ src/
│  ├─ tests/        # cargo test + proptest
│  └─ benches/      # criterion benchmarks
├─ web/             # React + Vite app
│  ├─ src/
│  │  ├─ components/   # shadcn/ui + app components
│  │  ├─ store/        # Zustand stores
│  │  ├─ db/           # Dexie setup
│  │  └─ worker/       # Web Worker + Comlink wrapper around WASM
│  └─ e2e/          # Playwright tests
├─ shared/          # Zod schemas + generated TS types from Rust
├─ .github/workflows/  # CI/CD
└─ pnpm-workspace.yaml
```

---

## Testing

| Scope              | Tool                               | Checks                                                                  |
| ------------------ | ---------------------------------- | ----------------------------------------------------------------------- |
| Solver unit tests  | `cargo test`                       | Encodings and individual constraints                                    |
| Solver correctness | **proptest**                       | On random problems, every solution returned meets every hard constraint |
| Solver performance | **criterion**                      | Solve time on benchmark shows                                           |
| UI components      | **Vitest** + React Testing Library | Forms, stores, rendering                                                |
| End to end         | **Playwright**                     | Load a sample show → solve → see ranked results → drag to edit          |

## Code Quality

- **TypeScript:** ESLint + Prettier
- **Rust:** `clippy` + `rustfmt`

## CI/CD: GitHub Actions → GitHub Pages

On every push or pull request:

1. Install Rust and pnpm, then build the WASM package with `wasm-pack`.
2. Lint (ESLint, Prettier, clippy, rustfmt).
3. Run tests (cargo test, Vitest, Playwright).

On merge to `main`, also:

4. Run `vite build`, then publish `web/dist` to GitHub Pages (`actions/upload-pages-artifact` + `actions/deploy-pages`).

Free for public repositories.

---

## Not Used, and Why

- **Backend / database (Node, Postgres):** GitHub Pages can't host one. If sync across devices is needed later, **Supabase's free tier** can be added beside Dexie without changing the architecture.
- **Python solvers (OR-Tools via Pyodide):** a 10MB+ download and slow in the browser.
- **Next.js:** its server features can't run on a static host.
- **Other bundlers (webpack, Rspack, Turbopack):** Vite is the standard for React apps on static hosts.
