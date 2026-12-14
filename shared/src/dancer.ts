import * as z from "zod";

/**
 * Placeholder to prove the shared → web wiring works.
 * Stage 1.4 replaces this with the real problem model.
 */
export const DancerSchema = z.strictObject({
    id: z.string().min(1),
    name: z.string().min(1),
});

export type Dancer = z.infer<typeof DancerSchema>;
