import { expose } from "comlink";
import { solveOutcomeSchema, type Problem, type SolveOutcome } from "@casting-manager/shared";

const solverApi = {
    async solve(problem: Problem): Promise<SolveOutcome> {
        // Imported here, not at the top: loading WASM is async, and any message
        // that arrives before expose() runs is lost
        const { solve } = await import("@solver");

        return solveOutcomeSchema.parse(solve(problem));
    },
};

export type SolverApi = typeof solverApi;

expose(solverApi);
