import { z } from "zod";
import type { Dance } from "./generated/Dance";
import type { Dancer } from "./generated/Dancer";
import type { Show } from "./generated/Show";
import type { CNFResult } from "./generated/CNFResult";
import type { Problem } from "./generated/Problem";
import type { SolveOutcome } from "./generated/SolveOutcome";
import type { Gender } from "./generated/Gender";
import type { Bound } from "./generated/Bound";
import type { Makeup } from "./generated/Makeup";
import type { Variant } from "./generated/Variant";
import type { CastingShape } from "./generated/CastingShape";
import type { Requirement } from "./generated/Requirement";

const u32 = z.uint32();
const str = z.string().min(1);

export const boundSchema = z.union([
    z.strictObject({ Exact: u32 }),
    z.strictObject({
        Range: z.strictObject({ min: u32, max: u32 }).refine(({ min, max }) => min < max, {
            path: ["max"],
            error: "Max must be greater than min",
        }),
    }),
]) satisfies z.ZodType<Bound>;

export const showSchema = z.strictObject({
    name: str,
    runtime: boundSchema,
    global_min_change_time: u32,
    global_dance_bound: z.nullable(boundSchema),
}) satisfies z.ZodType<Show>;

export const genderSchema = z.enum(["Male", "Female"]) satisfies z.ZodType<Gender>;

const GENDER_ORDER: Record<Gender, number> = {
    Female: 0,
    Male: 1,
};

export function compareByGender(a: Dancer, b: Dancer): number {
    return GENDER_ORDER[a.gender] - GENDER_ORDER[b.gender];
}

export const dancerSchema = z.strictObject({
    id: u32,
    first_name: str,
    last_name: str,
    gender: genderSchema,
    dance_bound: z.nullable(boundSchema),
}) satisfies z.ZodType<Dancer>;

export function fullName(dancer: Dancer): string {
    return `${dancer.first_name} ${dancer.last_name}`;
}

export const makeupSchema = z.enum([
    "Anyone",
    "Partner",
    "AllMale",
    "AllFemale",
]) satisfies z.ZodType<Makeup>;

export const variantSchema = z.union([
    z.strictObject({ Single: z.strictObject({ alt_bound: boundSchema }) }),
    z.literal("Double"),
    z.strictObject({ DoubleIfNeeded: z.strictObject({ alt_bound: boundSchema }) }),
]) satisfies z.ZodType<Variant>;

export const castingShapeSchema = z.strictObject({
    size_bound: boundSchema,
    makeup: makeupSchema,
    variant: variantSchema,
}) satisfies z.ZodType<CastingShape>;

export const requirementSchema = z.union([
    z.literal("Required"),
    z.strictObject({ Optional: z.strictObject({ priority: u32 }) }),
]) satisfies z.ZodType<Requirement>;

export const danceSchema = z.strictObject({
    id: u32,
    name: str,
    length_seconds: u32.min(1),
    cast_shape: castingShapeSchema,
    named_roles: z.array(str),
    energy: u32,
    style: str,
    late_entrances: z.array(u32),
    early_exits: z.array(u32),
    requirement: requirementSchema,
}) satisfies z.ZodType<Dance>;

export const problemSchema = z
    .strictObject({
        dancers: z.array(dancerSchema),
        dances: z.array(danceSchema),
    })
    .refine(
        ({ dancers, dances }) => {
            const ids = [...dancers, ...dances].map(({ id }) => id);
            return new Set(ids).size === ids.length;
        },
        { error: "Every dancer and dance needs its own id" },
    ) satisfies z.ZodType<Problem>;

export const cnfResultSchema = z.strictObject({
    casting: z.array(z.strictObject({ dance: u32, dancers: z.array(u32) })),
    ordering: z.array(u32),
}) satisfies z.ZodType<CNFResult>;

export const solveOutcomeSchema = z.discriminatedUnion("status", [
    z.strictObject({ status: z.literal("solved"), result: cnfResultSchema }),
    z.strictObject({ status: z.literal("infeasible") }),
]) satisfies z.ZodType<SolveOutcome>;
