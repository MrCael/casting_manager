import { z } from "zod";

export const showSchema = z.object({
    id: z.bigint().nonnegative(),
    name: z.string(),
    dances: z.array(z.bigint().nonnegative()),
    dancers: z.array(z.bigint().nonnegative()),
});

export const genderSchema = z.enum(["Male", "Female"]);

export const dancerSchema = z.object({
    id: z.bigint().nonnegative(),
    name: z.string(),
    gender: genderSchema,
});

export const danceSchema = z.object({
    id: z.bigint().nonnegative(),
    name: z.string(),
    length: z.bigint().nonnegative(),
    min_cast: z.bigint().nonnegative(),
    max_cast: z.bigint().nonnegative(),
});
