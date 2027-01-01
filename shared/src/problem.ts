import { z } from "zod";
import type { Dance } from "./generated/Dance";
import type { Dancer } from "./generated/Dancer";
import type { Show } from "./generated/Show";
import type { CNFResult } from "./generated/CNFResult";
import type { Problem } from "./generated/Problem";
import type { SolveOutcome } from "./generated/SolveOutcome";
import type { Gender } from "./generated/Gender";

const u32 = z.uint32();
const str = z.string().min(1);

export const showSchema = z
    .strictObject({
        id: u32,
        name: str,
        dances: z.array(u32),
        dancers: z.array(u32),
    })
    .refine((show) => show.dances.every((dance) => !show.dancers.includes(dance)), {
        path: ["dances"],
        error: "A dancer and a dance cannot share an id",
    }) satisfies z.ZodType<Show>;

export const genderSchema = z.enum(["Male", "Female"]);

const GENDER_ORDER: Record<Gender, number> = {
    Female: 0,
    Male: 1,
};

export function compareByGender(a: Dancer, b: Dancer): number {
    return GENDER_ORDER[a.gender] - GENDER_ORDER[b.gender];
}

export const dancerSchema = z.strictObject({
    id: u32,
    first_name: str.min(1),
    last_name: str.min(1),
    gender: genderSchema,
}) satisfies z.ZodType<Dancer>;

export function fullName(dancer: Dancer): string {
    return `${dancer.first_name} ${dancer.last_name}`;
}

export const danceSchema = z
    .strictObject({
        id: u32,
        name: str.min(1),
        length_seconds: u32.min(1),
        min_cast: u32,
        max_cast: u32,
    })
    .refine((dance) => dance.min_cast <= dance.max_cast, {
        path: ["max_cast"],
        error: "Max cast must be at least min cast",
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
