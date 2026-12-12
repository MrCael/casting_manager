import { describe, expect, it } from "vitest";
import { DancerSchema } from "./dancer";

describe("DancerSchema", () => {
    it("accepts a valid dancer", () => {
        expect(DancerSchema.parse({ id: "d1", name: "Ana" })).toEqual({ id: "d1", name: "Ana" });
    });

    it("rejects an empty name", () => {
        expect(DancerSchema.safeParse({ id: "d1", name: "" }).success).toBe(false);
    });

    it("rejects a missing id", () => {
        expect(DancerSchema.safeParse({ name: "Ana" }).success).toBe(false);
    });
});
