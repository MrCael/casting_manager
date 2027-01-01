import { beforeEach, describe, expect, it, vi } from "vitest";
import type { SolveOutcome } from "@casting-manager/shared";
import { solveProblem } from "@/worker/solver";
import { useProjectStore } from "./projectStore";
import { SAMPLE_PROBLEM } from "./sampleProblem";

// Node has no Web Worker, and these tests are about the store, not the solver
vi.mock("@/worker/solver", () => ({ solveProblem: vi.fn() }));

const solveMock = vi.mocked(solveProblem);
const infeasible: SolveOutcome = { status: "infeasible" };

describe("solve", () => {
    beforeEach(() => {
        solveMock.mockReset();
        useProjectStore.setState(useProjectStore.getInitialState(), true);
    });

    it("stores the outcome with the problem it answers", async () => {
        solveMock.mockResolvedValue(infeasible);
        const { problem, solve } = useProjectStore.getState();

        const solving = solve();
        expect(useProjectStore.getState().solveState).toEqual({ status: "solving" });

        await solving;
        expect(solveMock).toHaveBeenCalledWith(problem);
        expect(useProjectStore.getState().solveState).toEqual({
            status: "done",
            problem,
            outcome: infeasible,
        });
    });

    it("stores the message when the solver fails", async () => {
        vi.spyOn(console, "error").mockImplementation(() => undefined);
        solveMock.mockRejectedValue(new Error("boom"));

        await useProjectStore.getState().solve();

        expect(useProjectStore.getState().solveState).toEqual({
            status: "failed",
            message: "boom",
        });
    });

    it("ignores a second solve while one is running", async () => {
        solveMock.mockResolvedValue(infeasible);
        const { solve } = useProjectStore.getState();

        await Promise.all([solve(), solve()]);

        expect(solveMock).toHaveBeenCalledTimes(1);
    });
});

describe("loadSample", () => {
    it("replaces the empty project with the sample", () => {
        useProjectStore.setState(useProjectStore.getInitialState(), true);
        expect(useProjectStore.getState().problem.dances).toEqual([]);

        useProjectStore.getState().loadSample();
        expect(useProjectStore.getState().problem).toEqual(SAMPLE_PROBLEM);
    });
});
