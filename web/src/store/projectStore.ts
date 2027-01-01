import { create } from "zustand";
import type { Problem, SolveOutcome } from "@casting-manager/shared";
import { solveProblem } from "@/worker/solver";
import { SAMPLE_PROBLEM } from "./sampleProblem";

export type SolveState =
    | { status: "idle" }
    | { status: "solving" }
    // Keeps the problem that was solved: the outcome only holds ids, and the
    // project may be edited after the solve
    | { status: "done"; problem: Problem; outcome: SolveOutcome }
    | { status: "failed"; message: string };

interface ProjectStore {
    problem: Problem;
    solveState: SolveState;
    loadSample: () => void;
    solve: () => Promise<void>;
}

const EMPTY_PROBLEM: Problem = { dancers: [], dances: [] };

export const useProjectStore = create<ProjectStore>()((set, get) => ({
    problem: EMPTY_PROBLEM,
    solveState: { status: "idle" },

    loadSample: () => {
        set({ problem: SAMPLE_PROBLEM });
    },

    solve: async () => {
        const { problem, solveState } = get();
        if (solveState.status === "solving") return;

        set({ solveState: { status: "solving" } });

        try {
            const outcome = await solveProblem(problem);
            set({ solveState: { status: "done", problem, outcome } });
        } catch (error) {
            console.error(error);
            const message = error instanceof Error ? error.message : String(error);
            set({ solveState: { status: "failed", message } });
        }
    },
}));
