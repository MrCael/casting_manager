import { describe, expect, it } from "vitest";
import type { Problem } from "@casting-manager/shared";
import { buildLineup } from "./lineup";

const problem: Problem = {
    dancers: [
        {
            id: 0,
            first_name: "Abigail",
            last_name: "Erickson",
            gender: "Female",
            dance_bound: null,
        },
        { id: 1, first_name: "Ben", last_name: "Lopez", gender: "Male", dance_bound: null },
    ],
    dances: [
        {
            id: 2,
            name: "Opener",
            length_seconds: 180,
            cast_shape: {
                size_bound: { Range: { min: 1, max: 2 } },
                makeup: "Anyone",
                variant: { Single: { alt_bound: { Exact: 0 } } },
            },
            named_roles: [],
            energy: 0,
            style: "Folk",
            late_entrances: [],
            early_exits: [],
            requirement: "Required",
        },
        {
            id: 3,
            name: "Finale",
            length_seconds: 240,
            cast_shape: {
                size_bound: { Range: { min: 1, max: 2 } },
                makeup: "Anyone",
                variant: { Single: { alt_bound: { Exact: 0 } } },
            },
            named_roles: [],
            energy: 0,
            style: "Folk",
            late_entrances: [],
            early_exits: [],
            requirement: "Required",
        },
    ],
};

const casting = [
    { dance: 2, dancers: [0] },
    { dance: 3, dancers: [0, 1] },
];

describe("buildLineup", () => {
    it("follows the running order, not the input order", () => {
        const lineup = buildLineup(problem, { casting, ordering: [3, 2] });

        expect(lineup.map(({ dance }) => dance.name)).toEqual(["Finale", "Opener"]);
        expect(lineup.map(({ dancerIds }) => [...dancerIds])).toEqual([[0, 1], [0]]);
    });

    it("rejects a dance that is not in the problem", () => {
        expect(() => buildLineup(problem, { casting, ordering: [99] })).toThrow("99");
    });
});
