import { describe, expect, it } from "vitest";
import {
    showSchema,
    genderSchema,
    dancerSchema,
    danceSchema,
    problemSchema,
    solveOutcomeSchema,
} from "./problem";

describe("showSchema", () => {
    const validShow = {
        id: 0,
        name: "Journey",
        dances: [0, 1, 2, 3],
        dancers: [4, 5, 6, 7],
    };

    it("accepts a valid show", () => {
        expect(showSchema.parse(validShow)).toEqual(validShow);
    });

    it("rejects an empty name", () => {
        const result = showSchema.safeParse({ ...validShow, name: "" });

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual(["name"]);
    });

    it("rejects a missing id", () => {
        const result = showSchema.safeParse({
            name: "Journey",
            dances: [0, 1, 2, 3],
            dancers: [4, 5, 6, 7],
        });

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual(["id"]);
    });

    it("rejects shared dance and dancer ids", () => {
        const result = showSchema.safeParse({ ...validShow, dancers: [0, 5, 6, 7] });

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual(["dances"]);
    });
});

describe("genderSchema", () => {
    it.each(["Male", "Female"])("accepts %s", (gender) => {
        expect(genderSchema.parse(gender)).toBe(gender);
    });

    it.each(["male", "Other", "", null])("rejects %j", (gender) => {
        expect(genderSchema.safeParse(gender).success).toBe(false);
    });
});

describe("dancerSchema", () => {
    const validDancer = { id: 0, first_name: "Abigail", last_name: "Erickson", gender: "Female" };

    it("accepts a valid dancer", () => {
        expect(dancerSchema.parse(validDancer)).toEqual(validDancer);
    });

    it("rejects a missing id", () => {
        const result = dancerSchema.safeParse({
            first_name: "Abigail",
            last_name: "Erickson",
            gender: "Female",
        });

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual(["id"]);
    });

    it.each([
        { field: "id", value: -1 },
        { field: "first_name", value: "" },
        { field: "last_name", value: "" },
        { field: "gender", value: "female" },
    ])("rejects $field = $value", ({ field, value }) => {
        const result = dancerSchema.safeParse({ ...validDancer, [field]: value });

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual([field]);
    });

    it("rejects an unknown field", () => {
        const result = dancerSchema.safeParse({ ...validDancer, age: 20 });

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.code).toBe("unrecognized_keys");
    });
});

describe("danceSchema", () => {
    const validDance = { id: 0, name: "Opener", length_seconds: 210, min_cast: 4, max_cast: 8 };

    it("accepts a valid dance", () => {
        expect(danceSchema.parse(validDance)).toEqual(validDance);
    });

    it("accepts a min cast equal to the max cast", () => {
        expect(danceSchema.safeParse({ ...validDance, min_cast: 8 }).success).toBe(true);
    });

    it("rejects a min cast above the max cast", () => {
        const result = danceSchema.safeParse({ ...validDance, min_cast: 9 });

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual(["max_cast"]);
    });

    it("rejects a missing length", () => {
        const result = danceSchema.safeParse({ id: 0, name: "Opener", min_cast: 4, max_cast: 8 });

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual(["length_seconds"]);
    });

    // Rust stores these numbers as u32: whole, non-negative and below 2^32.
    it.each([
        { field: "id", value: 2 ** 32 },
        { field: "name", value: "" },
        { field: "length_seconds", value: 0 },
        { field: "length_seconds", value: 3.5 },
        { field: "min_cast", value: -1 },
        { field: "max_cast", value: "8" },
    ])("rejects $field = $value", ({ field, value }) => {
        const result = danceSchema.safeParse({ ...validDance, [field]: value });

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual([field]);
    });

    it("rejects an unknown field", () => {
        const result = danceSchema.safeParse({ ...validDance, length: 210 });

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.code).toBe("unrecognized_keys");
    });
});

describe("problemSchema", () => {
    const dancer = { id: 0, first_name: "Abigail", last_name: "Erickson", gender: "Female" };
    const dance = { id: 1, name: "Opener", length_seconds: 180, min_cast: 1, max_cast: 1 };

    it("accepts a valid problem", () => {
        const problem = { dancers: [dancer], dances: [dance] };

        expect(problemSchema.parse(problem)).toEqual(problem);
    });

    it("rejects a repeated id", () => {
        const problem = { dancers: [dancer, dancer], dances: [dance] };

        expect(problemSchema.safeParse(problem).success).toBe(false);
    });
});

describe("solveOutcomeSchema", () => {
    it("accepts both outcomes", () => {
        const solved = {
            status: "solved",
            result: { casting: [{ dance: 1, dancers: [0] }], ordering: [1] },
        };

        expect(solveOutcomeSchema.parse(solved)).toEqual(solved);
        expect(solveOutcomeSchema.parse({ status: "infeasible" })).toEqual({
            status: "infeasible",
        });
    });

    it("rejects a solved outcome without a result", () => {
        expect(solveOutcomeSchema.safeParse({ status: "solved" }).success).toBe(false);
    });
});
