import type { Problem, SolveOutcome } from "@casting-manager/shared";

export type SolveResult = Extract<SolveOutcome, { status: "solved" }>["result"];

export interface LineupEntry {
    dance: Problem["dances"][number];
    dancerIds: ReadonlySet<number>;
}

/** Joins a result's ids back to the problem's dances, in running order. */
export function buildLineup(problem: Problem, result: SolveResult): LineupEntry[] {
    return result.ordering.map((id) => {
        const dance = problem.dances.find((d) => d.id === id);
        const cast = result.casting.find((c) => c.dance === id);

        if (!dance || !cast) throw new Error(`Result has no match for dance ${String(id)}`);

        return { dance, dancerIds: new Set(cast.dancers) };
    });
}
