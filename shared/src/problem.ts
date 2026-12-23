import { z } from "zod";

export const showSchema = z.object({
    id: z.number().int().nonnegative(),
    name: z.string(),
    dances: z.array(z.number().int().nonnegative()),
    dancers: z.array(z.number().int().nonnegative()),
});

export const genderSchema = z.enum(["Male", "Female"]);

export const dancerSchema = z.object({
    id: z.number().int().nonnegative(),
    name: z.string(),
    gender: genderSchema,
});

export const danceSchema = z.object({
    id: z.number().int().nonnegative(),
    name: z.string(),
    length: z.number().int().nonnegative(),
});
