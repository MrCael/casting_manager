import { describe, expect, it } from "vitest";
import {
    showSchema,
    genderSchema,
    dancerSchema,
    danceSchema,
    problemSchema,
    solveOutcomeSchema,
    boundSchema,
    makeupSchema,
    variantSchema,
    castingShapeSchema,
    requirementSchema,
} from "./problem";

describe("boundSchema", () => {
    it("accepts an exact bound", () => {
        const validBound = { Exact: 5 };
        expect(boundSchema.parse(validBound)).toEqual(validBound);
    });

    it("accepts a range bound with min less than max", () => {
        const validBound = { Range: { min: 3, max: 7 } };
        expect(boundSchema.parse(validBound)).toEqual(validBound);
    });

    it("rejects a negative exact bound", () => {
        const invalidBound = { Exact: -5 };
        const result = boundSchema.safeParse(invalidBound);

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual(["Exact"]);
    });

    it("rejects a range bound with min greater than or equal to max", () => {
        const invalidBound = { Range: { min: 7, max: 3 } };
        const result = boundSchema.safeParse(invalidBound);
        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual(["Range", "max"]);
    });

    it("rejects an invalid union", () => {
        const invalidBound = { Unknown: 5 };
        const result = boundSchema.safeParse(invalidBound);
        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.code).toBe("invalid_union");
    });
});

describe("showSchema", () => {
    const validShow = {
        name: "Journey",
        runtime: { Exact: 120 },
        global_min_change_time: 10,
        global_dance_bound: null,
    };

    it("accepts a valid show", () => {
        expect(showSchema.parse(validShow)).toEqual(validShow);
    });

    it("rejects an empty name", () => {
        const result = showSchema.safeParse({ ...validShow, name: "" });

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual(["name"]);
    });

    it.each([
        { field: "runtime" },
        { field: "global_min_change_time" },
        { field: "global_dance_bound" },
    ])("rejects a missing $field", ({ field }) => {
        const showCopy = { ...validShow, [field]: undefined };
        const result = showSchema.safeParse(showCopy);

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual([field]);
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
    const validDancer = {
        id: 0,
        first_name: "Abigail",
        last_name: "Erickson",
        gender: "Female",
        dance_bound: null,
    };

    it("accepts a valid dancer", () => {
        expect(dancerSchema.parse(validDancer)).toEqual(validDancer);
    });

    it.each([
        { field: "id" },
        { field: "first_name" },
        { field: "last_name" },
        { field: "gender" },
        { field: "dance_bound" },
    ])("rejects a missing $field", ({ field }) => {
        const dancerCopy = { ...validDancer, [field]: undefined };
        const result = dancerSchema.safeParse(dancerCopy);

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual([field]);
    });

    it.each([
        { field: "id", value: -1 },
        { field: "first_name", value: "" },
        { field: "last_name", value: "" },
        { field: "gender", value: "female" },
        { field: "dance_bound", value: "invalid" },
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

describe("makeupSchema", () => {
    it.each(["Anyone", "Partner", "AllMale", "AllFemale"])("accepts %s", (makeup) => {
        expect(makeupSchema.parse(makeup)).toBe(makeup);
    });

    it.each(["anyone", "partner", "allmale", "allfemale", "", null])("rejects %j", (makeup) => {
        expect(makeupSchema.safeParse(makeup).success).toBe(false);
    });
});

describe("variantSchema", () => {
    it("accepts a Single variant with alt_bound", () => {
        const validVariant = { Single: { alt_bound: { Exact: 5 } } };
        expect(variantSchema.parse(validVariant)).toEqual(validVariant);
    });

    it("accepts a Double variant", () => {
        const validVariant = "Double";
        expect(variantSchema.parse(validVariant)).toBe(validVariant);
    });

    it("accepts a DoubleIfNeeded variant with alt_bound", () => {
        const validVariant = { DoubleIfNeeded: { alt_bound: { Range: { min: 3, max: 5 } } } };
        expect(variantSchema.parse(validVariant)).toEqual(validVariant);
    });

    it("rejects an unrecognized variant", () => {
        const invalidVariant = { Unknown: { alt_bound: { Exact: 5 } } };
        const result = variantSchema.safeParse(invalidVariant);
        expect(result.success).toBe(false);
    });
});

describe("castingShapeSchema", () => {
    const validCastingShape = {
        size_bound: { Range: { min: 4, max: 8 } },
        makeup: "Anyone",
        variant: { Single: { alt_bound: { Exact: 5 } } },
    };

    it("accepts a valid casting shape", () => {
        expect(castingShapeSchema.parse(validCastingShape)).toEqual(validCastingShape);
    });

    it.each([{ field: "size_bound" }, { field: "makeup" }, { field: "variant" }])(
        "rejects a missing $field",
        ({ field }) => {
            const castingShapeCopy = { ...validCastingShape, [field]: undefined };
            const result = castingShapeSchema.safeParse(castingShapeCopy);

            expect(result.success).toBe(false);
            expect(result.error?.issues[0]?.path).toEqual([field]);
        },
    );

    it("rejects an unknown field", () => {
        const result = castingShapeSchema.safeParse({ ...validCastingShape, unknown: 123 });
        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.code).toBe("unrecognized_keys");
    });
});

describe("requirementSchema", () => {
    it("accepts 'Required' as a valid requirement", () => {
        expect(requirementSchema.parse("Required")).toBe("Required");
    });

    it("accepts 'Optional' with a priority as a valid requirement", () => {
        expect(requirementSchema.parse({ Optional: { priority: 1 } })).toEqual({
            Optional: { priority: 1 },
        });
    });

    it.each(["", "RandomString", null])("rejects an unrecognized requirement: %s", (value) => {
        const result = requirementSchema.safeParse(value);
        expect(result.success).toBe(false);
    });

    it("rejects 'Optional' without a priority", () => {
        const result = requirementSchema.safeParse({ Optional: {} });
        expect(result.success).toBe(false);
    });
});

describe("danceSchema", () => {
    const validDance = {
        id: 0,
        name: "Hopak",
        length_seconds: 210,
        cast_shape: {
            size_bound: { Range: { min: 4, max: 8 } },
            makeup: "Anyone",
            variant: { Single: { alt_bound: { Range: { min: 3, max: 5 } } } },
        },
        named_roles: [],
        energy: 5,
        style: "Ukrainian",
        late_entrances: [],
        early_exits: [],
        requirement: "Required",
    };

    it("accepts a valid dance", () => {
        expect(danceSchema.parse(validDance)).toEqual(validDance);
    });

    it.each([
        { field: "id" },
        { field: "name" },
        { field: "length_seconds" },
        { field: "cast_shape" },
        { field: "named_roles" },
        { field: "energy" },
        { field: "style" },
        { field: "late_entrances" },
        { field: "early_exits" },
        { field: "requirement" },
    ])("rejects a missing $field", ({ field }) => {
        const danceCopy = { ...validDance, [field]: undefined };
        const result = danceSchema.safeParse(danceCopy);

        expect(result.success).toBe(false);
        expect(result.error?.issues[0]?.path).toEqual([field]);
    });

    // Rust stores these numbers as u32: whole, non-negative and below 2^32.
    it.each([
        { field: "id", value: 2 ** 32 },
        { field: "name", value: "" },
        { field: "length_seconds", value: 0 },
        { field: "length_seconds", value: 3.5 },
        { field: "cast_shape", value: null },
        { field: "named_roles", value: null },
        { field: "energy", value: -1 },
        { field: "style", value: "" },
        { field: "late_entrances", value: null },
        { field: "early_exits", value: null },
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
    const dancer = {
        id: 0,
        first_name: "Abigail",
        last_name: "Erickson",
        gender: "Female",
        dance_bound: null,
    };
    const dance = {
        id: 1,
        name: "Hopak",
        length_seconds: 180,
        cast_shape: {
            size_bound: { Range: { min: 1, max: 5 } },
            makeup: "Partner",
            variant: { DoubleIfNeeded: { alt_bound: { Range: { min: 0, max: 1 } } } },
        },
        named_roles: [],
        energy: 5,
        style: "Ukrainian",
        late_entrances: [],
        early_exits: [],
        requirement: "Required",
    };

    it("accepts a valid problem", () => {
        const problem = { dancers: [dancer], dances: [dance] };

        expect(problemSchema.parse(problem)).toEqual(problem);
    });

    it("rejects a missing dancers field", () => {
        const problem = { dances: [dance] };

        expect(problemSchema.safeParse(problem).success).toBe(false);
    });

    it("rejects a missing dances field", () => {
        const problem = { dancers: [dancer] };

        expect(problemSchema.safeParse(problem).success).toBe(false);
    });

    it("rejects an unknown field", () => {
        const problem = { dancers: [dancer], dances: [dance], unknown: true };

        expect(problemSchema.safeParse(problem).success).toBe(false);
    });

    it("rejects repeated dance ids", () => {
        const problem = { dancers: [dancer], dances: [dance, dance] };

        expect(problemSchema.safeParse(problem).success).toBe(false);
    });

    it("rejects repeated dancer ids", () => {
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

    it("rejects a result with no status", () => {
        const invalidOutcome = { result: { casting: [{ dance: 1, dancers: [0] }], ordering: [1] } };

        expect(solveOutcomeSchema.safeParse(invalidOutcome).success).toBe(false);
    });
});
