import { wrap } from "comlink";
import type { Problem, SolveOutcome } from "@casting-manager/shared";
import type { SolverApi } from "./solver.worker";

const worker = new Worker(new URL("./solver.worker.ts", import.meta.url), {
    type: "module",
    name: "solver",
});

const solver = wrap<SolverApi>(worker);

/** Solves a problem in the solver worker, off the main thread. */
export function solveProblem(problem: Problem): Promise<SolveOutcome> {
    return solver.solve(problem);
}
